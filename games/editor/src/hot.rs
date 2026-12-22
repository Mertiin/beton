//! Build + hot-reload a game `cdylib` into the editor.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use beton::{ComponentRegistry, Context, PluginVTable, BETON_ABI, PLUGIN_ENTRY};
use libloading::Library;

/// Result of a background cargo build.
#[derive(Clone, Debug)]
pub enum BuildEvent {
    Started,
    Log(String),
    Finished { ok: bool, dll: Option<PathBuf>, log: String },
}

/// Loaded plugin image + entry table.
pub struct LoadedPlugin {
    _lib: Library,
    vtable: *const PluginVTable,
}

// SAFETY: PluginVTable is immutable static data inside the DLL; we only call it
// from the editor UI/render thread while the Library is alive.
unsafe impl Send for LoadedPlugin {}
unsafe impl Sync for LoadedPlugin {}

impl LoadedPlugin {
    /// Register components into `registry`.
    pub fn register(&self, registry: &mut ComponentRegistry) {
        let vt = unsafe { &*self.vtable };
        (vt.register)(registry);
    }

    /// Run one Play frame. Returns `false` if the plugin panicked.
    pub fn update(&self, ctx: &mut Context<'_>) -> bool {
        let vt = unsafe { &*self.vtable };
        let ptr = ctx as *mut Context<'_> as *mut ();
        (vt.update_raw)(ptr)
    }

    /// Raw update function pointer for [`crate::preview::ScenePreview::plugin_update`].
    pub fn update_fn(&self) -> fn(*mut ()) -> bool {
        unsafe { (*self.vtable).update_raw }
    }

    pub fn abi(&self) -> &'static str {
        unsafe { (*self.vtable).abi }
    }
}

/// Locate the built cdylib for `crate_name` in the cargo target dir.
pub fn find_cdylib(target_dir: &Path, crate_name: &str, profile: &str) -> Option<PathBuf> {
    let dir = target_dir.join(profile);
    let stem = crate_name.replace('-', "_");
    let candidates = [
        dir.join(format!("{stem}.dll")),
        dir.join(format!("lib{stem}.dll")),
        dir.join(format!("lib{stem}.so")),
        dir.join(format!("lib{stem}.dylib")),
        dir.join(format!("{stem}.so")),
        dir.join(format!("{stem}.dylib")),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Copy `src` to a unique temp path next to it (Windows locks loaded DLLs).
pub fn copy_for_load(src: &Path) -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let file_name = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("plugin");
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("dll");
    let dest = src
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{file_name}_hot_{stamp}.{ext}"));
    fs::copy(src, &dest).map_err(|e| format!("copy plugin: {e}"))?;
    Ok(dest)
}

/// Load a plugin DLL and verify [`BETON_ABI`].
pub fn load_plugin(path: &Path) -> Result<LoadedPlugin, String> {
    // SAFETY: path points at a cargo-built cdylib exporting `beton_plugin_v1`.
    let lib = unsafe { Library::new(path) }.map_err(|e| format!("load {}: {e}", path.display()))?;
    let entry: libloading::Symbol<unsafe extern "C" fn() -> *const PluginVTable> =
        unsafe { lib.get(PLUGIN_ENTRY) }.map_err(|e| format!("missing entry: {e}"))?;
    let vtable = unsafe { entry() };
    if vtable.is_null() {
        return Err("plugin returned null vtable".into());
    }
    let abi = unsafe { (*vtable).abi };
    if abi != BETON_ABI {
        return Err(format!(
            "ABI mismatch: plugin `{abi}` vs host `{BETON_ABI}` (rebuild both with the same profile)"
        ));
    }
    Ok(LoadedPlugin {
        _lib: lib,
        vtable,
    })
}

/// Build a fresh registry: builtins + plugin registrations.
pub fn registry_with_plugin(plugin: Option<&LoadedPlugin>) -> ComponentRegistry {
    let mut reg = ComponentRegistry::with_builtins();
    if let Some(p) = plugin {
        p.register(&mut reg);
    }
    reg
}

pub const HOST_PROFILE: &str = if cfg!(debug_assertions) { "debug" } else { "release" };

/// Keep the plugin's World layout and build profile in sync with the host.
pub fn plugin_build(crate_name: &str, profile: &str) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "-p", crate_name, "--lib"]);
    if beton::PHYSICS_ENABLED {
        cmd.args(["--features", "beton/physics"]);
    }
    if profile == "release" {
        cmd.arg("--release");
    }
    cmd
}

/// Spawn `cargo build -p crate` on a background thread; events go to `tx`.
pub fn start_build(workspace: PathBuf, crate_name: String, profile: String, tx: Sender<BuildEvent>) {
    thread::spawn(move || {
        let _ = tx.send(BuildEvent::Started);
        let mut cmd = plugin_build(&crate_name, &profile);
        cmd.current_dir(&workspace)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let output = match cmd.output() {
            Ok(o) => o,
            Err(e) => {
                let _ = tx.send(BuildEvent::Finished {
                    ok: false,
                    dll: None,
                    log: format!("failed to spawn cargo: {e}"),
                });
                return;
            }
        };
        let mut log = String::new();
        log.push_str(&String::from_utf8_lossy(&output.stdout));
        log.push_str(&String::from_utf8_lossy(&output.stderr));
        for line in log.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev() {
            let _ = tx.send(BuildEvent::Log(line.to_string()));
        }
        // Prefer CARGO_TARGET_DIR (Cursor sandbox / custom target) over workspace/target.
        let target_dir = env_target_dir().unwrap_or_else(|| workspace.join("target"));
        let dll = find_cdylib(&target_dir, &crate_name, &profile);
        let _ = tx.send(BuildEvent::Finished {
            ok: output.status.success(),
            dll,
            log,
        });
    });
}

fn env_target_dir() -> Option<PathBuf> {
    std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from)
}

/// Debounced filesystem watcher for a crate's `src/` folder.
pub struct SourceWatch {
    rx: Receiver<()>,
    _join: Option<thread::JoinHandle<()>>,
}

impl SourceWatch {
    pub fn spawn(src_dir: PathBuf) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let join = thread::spawn(move || {
            let mut last = Instant::now() - Duration::from_secs(10);
            loop {
                thread::sleep(Duration::from_millis(500));
                let changed = newest_mtime(&src_dir)
                    .map(|t| {
                        let elapsed = last.elapsed();
                        // Re-check every half second; fire when mtime is recent.
                        let age = SystemTime::now().duration_since(t).unwrap_or_default();
                        age < Duration::from_secs(2) && elapsed > Duration::from_millis(800)
                    })
                    .unwrap_or(false);
                if changed {
                    last = Instant::now();
                    let _ = tx.send(());
                }
            }
        });
        Ok(Self {
            rx,
            _join: Some(join),
        })
    }

    pub fn take_change(&self) -> bool {
        let mut any = false;
        while self.rx.try_recv().is_ok() {
            any = true;
        }
        any
    }
}

fn newest_mtime(dir: &Path) -> Option<SystemTime> {
    let mut best = None;
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(t) = newest_mtime(&path) {
                best = Some(best.map_or(t, |b: SystemTime| b.max(t)));
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Ok(meta) = path.metadata() {
                if let Ok(t) = meta.modified() {
                    best = Some(best.map_or(t, |b: SystemTime| b.max(t)));
                }
            }
        }
    }
    best
}
