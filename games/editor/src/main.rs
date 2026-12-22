//! Unity/Godot-style beton scene editor with hot-reloadable game plugins.

mod history;
mod layout;
use layout::{splitter, Edge, Layout};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use beton::{
    ComponentRegistry, GameObject, GameObjectId, Name, SceneFile, Session, Sprite, Vec3, World,
};
use editor::gizmo::{
    apply_move, apply_rotate, apply_scale, snap_pos, snap_rot, snap_scale, GizmoLayout, Handle,
    ToolMode,
};
use editor::hierarchy::{drop_action, filter_rows, DropAction, HierRow};
use editor::hot::{
    copy_for_load, find_cdylib, load_plugin, registry_with_plugin, start_build, BuildEvent,
    LoadedPlugin, SourceWatch,
};
use editor::inspector::{
    fields_from_value, parse_number_buffer, set_path, set_vec_axis, FieldKind,
};
use editor::ops::{
    delete_object, duplicate_object, next_object_name, rename_object, reparent_object,
};
use editor::preview::{ScenePreview, ViewMode};
use serde_json::{json, Value};
use zgui::prelude::*;
use zgui_wgpu::{SurfaceIntrinsic, SurfaceRenderCx, SurfaceRenderer};

const STYLE: &str = css!(
    ":root {
        background: #14161a;
        color: #e8eaed;
        font-family: system-ui, sans-serif; font-size: 13px;
        font-size: 13px;
    }
    .shell { flex-direction: column; width: 100%; height: 100%; }
    .menubar, .toolbar, .tabs {
        flex-direction: row; align-items: center; gap: 2px; padding: 3px 6px;
        border-bottom: 1px solid #171717; background: #303030;
    }
    .menubar { background: #262626; }
    .brand { color: #b7cde3; font-size: 12px; padding: 0 10px 0 4px; }
    .space { flex: 1; }
    .live { background: #263f56; }
    .tabs { background: #242424; padding: 0; gap: 0; }
    .tab { cursor: pointer; padding: 6px 15px; border-top: 2px solid #242424; color: #aaa; }
    .tab:hover { background: #383838; }
    .tab.active { border-top: 2px solid #589ee8; color: #fff; background: #393939; }
    .body { flex: 1; flex-direction: row; min-height: 0; min-width: 0; }
    .workspace, .viewport { flex: 1; min-height: 0; min-width: 0; }
    .panel, .files, .folders { padding: 7px; gap: 4px; overflow: auto; background: #343434; }
    .folders { border-right: 1px solid #191919; }
    .files { flex: 1; min-height: 0; min-width: 0; }
    .dock { background: #343434; min-height: 0; }
    .split { background: #181818; }
    .vertical { width: 4px; }
    .horizontal { height: 4px; }
    .split:hover { background: #589ee8; }
    .status { cursor: pointer; background: #242424; color: #c8c8c8; padding: 4px 10px; font-size: 12px; }
    .viewport { background: #202020; }
    .row-item {
        flex-direction: row; align-items: center; gap: 4px;
        padding: 4px 6px; border-radius: 1px; cursor: pointer;
    }
    .row-item:hover { background: #464646; }
    .row-item.selected { background: #355f87; color: #fff; }
    .twist { width: 16px; padding: 2px 0; color: #d2d2d2; cursor: pointer; font-size: 11px; }
    .tool {
        padding: 4px 10px; border-radius: 1px; background: #2b6cff; cursor: pointer;
    }
    .tool:hover { background: #555555; }
    .tool.dim { background: #414141; }
    .tool.dim:hover { background: #343a46; }
    .tool.on { background: #355f87; }
    .field { gap: 4px; padding: 7px 3px; border-top: 1px solid #202020; }
    .hidden { display: none; }
    .label { color: #d2d2d2; font-size: 12px; }
    .property { width: 76px; }
    .axis { flex-direction: row; gap: 4px; align-items: center; flex-wrap: wrap; }
    .hint { color: #adadad; font-size: 11px; }
    .edit {
        padding: 2px 6px; border-radius: 4px; background: #202020;
        border: 1px solid #202020; min-width: 56px; cursor: text;
    }
    .edit.active { border-color: #2b6cff; }
    .menu {
        padding: 4px; gap: 2px; background: #1e232c; border: 1px solid #202020;
        border-radius: 1px;
    }
"
);

#[derive(Clone, Copy)]
struct ObjDrag {
    id: GameObjectId,
}

struct GizmoDrag {
    handle: Handle,
    start: Vec3,
    start_pos: Vec3,
    start_scale: [f32; 2],
    start_angle: f32,
    start_rot: f32,
}

#[derive(Clone)]
enum EditTarget {
    Transform(&'static str),
    Component {
        name: String,
        path: Vec<String>,
        vec_index: Option<usize>,
    },
    Rename(GameObjectId),
    Search,
}

struct EditState {
    world: World,
    selected: Option<GameObjectId>,
    view: ViewMode,
    camera: (Vec3, f32),
}

struct EditorCore {
    // Drop both worlds before the library that owns component destructors.
    parked: Option<EditState>,
    paused: bool,
    step_once: bool,
    load_error: Option<String>,
    console: Vec<String>,
    session: Option<Session>,
    game: ScenePreview,
    playing: bool,
    selected: Option<GameObjectId>,
    collapsed: HashSet<GameObjectId>,
    obj_drag: Option<ObjDrag>,
    gizmo_drag: Option<GizmoDrag>,
    hier_drag: Option<GameObjectId>,
    status: String,
    hier_rev: u64,
    boot_notified: bool,
    project_root: PathBuf,
    scene_path: PathBuf,
    workspace_root: PathBuf,
    history: history::History,
    edit_snapshot: SceneFile,
    asset_files: Vec<String>,
    registry: ComponentRegistry,
    plugin: Option<LoadedPlugin>,
    game_crate: String,
    build_rx: Option<Receiver<BuildEvent>>,
    building: bool,
    source_watch: Option<SourceWatch>,
    tool: ToolMode,
    view_mode: ViewMode,
    snap: bool,
    show_grid: bool,
    edit: Option<(EditTarget, String)>,
    add_menu_open: bool,
    row_menu: Option<GameObjectId>,
    search: String,
}

impl EditorCore {
    fn new(project_root: PathBuf, workspace_root: PathBuf) -> Self {
        let scene_path = project_root.join("scenes/main.scene.json");
        let game_crate = load_game_crate(&project_root);
        let asset_files = list_image_assets(&project_root);
        Self {
            parked: None,
            paused: false,
            step_once: false,
            load_error: None,
            console: Vec::new(),
            session: None,
            game: ScenePreview::new(),
            playing: false,
            selected: None,
            collapsed: HashSet::new(),
            obj_drag: None,
            gizmo_drag: None,
            hier_drag: None,
            status: "Edit mode".into(),
            hier_rev: 0,
            boot_notified: false,
            project_root,
            scene_path,
            workspace_root,
            history: history::History::default(),
            edit_snapshot: SceneFile::default(),
            asset_files,
            registry: ComponentRegistry::with_builtins(),
            plugin: None,
            game_crate,
            build_rx: None,
            building: false,
            source_watch: None,
            tool: ToolMode::Move,
            view_mode: ViewMode::Scene,
            snap: true,
            show_grid: true,
            edit: None,
            add_menu_open: false,
            row_menu: None,
            search: String::new(),
        }
    }

    fn bump_hier(&mut self) {
        self.hier_rev = self.hier_rev.wrapping_add(1);
    }

    fn hierarchy_rows(&self) -> Vec<HierRow> {
        let Some(session) = self.session.as_ref() else {
            return Vec::new();
        };
        let world = session.world();
        let mut rows = Vec::new();
        let mut roots: Vec<_> = world
            .iter()
            .filter(|(_, o)| o.parent.is_none())
            .map(|(id, _)| id)
            .collect();
        roots.sort_by(|a, b| object_label(world, *a).cmp(&object_label(world, *b)));
        for root in roots {
            walk_hierarchy(world, root, 0, &self.collapsed, &mut rows);
        }
        filter_rows(&rows, &self.search)
    }

    fn object_name(&self, id: GameObjectId) -> String {
        let Some(session) = self.session.as_ref() else {
            return format!("{id:?}");
        };
        object_label(session.world(), id)
    }

    fn component_names_on(&self, id: GameObjectId) -> Vec<&'static str> {
        let Some(session) = self.session.as_ref() else {
            return Vec::new();
        };
        self.registry
            .type_names()
            .into_iter()
            .filter(|name| {
                self.registry
                    .get(name)
                    .is_some_and(|ty| (ty.has)(session.world(), id))
            })
            .collect()
    }

    fn capture_component(&self, id: GameObjectId, name: &str) -> Option<Value> {
        let session = self.session.as_ref()?;
        let ty = self.registry.get(name)?;
        (ty.capture)(session.world(), id)
    }

    fn start_play(&mut self) -> Result<(), String> {
        self.require_scene()?;
        capture_edit_snapshot(self);
        let session = self.session.as_mut().unwrap();
        let mut runtime = World::new();
        self.edit_snapshot
            .apply_to_world(&mut runtime, &self.registry, |path| {
                session.gfx_mut().load_texture(path)
            })?;
        self.parked = Some(EditState {
            world: std::mem::replace(session.world_mut(), runtime),
            selected: self.selected.take(),
            view: self.view_mode,
            camera: (self.game.cam_pos, self.game.cam_height),
        });
        self.reset_interaction();
        self.playing = true;
        self.view_mode = ViewMode::Game;
        self.status = "Playing".into();
        Ok(())
    }

    fn require_scene(&self) -> Result<(), String> {
        if self.playing {
            return Err("Stop Play before editing or saving the scene".into());
        }
        if let Some(err) = &self.load_error {
            return Err(format!("Scene unavailable: {err}"));
        }
        if self.session.is_none() {
            return Err("Waiting for the viewport".into());
        }
        Ok(())
    }

    fn reset_interaction(&mut self) {
        self.edit = None;
        self.row_menu = None;
        self.obj_drag = None;
        self.gizmo_drag = None;
        self.hier_drag = None;
        self.add_menu_open = false;
        self.paused = false;
        self.step_once = false;
        self.bump_hier();
    }

    fn stop_play(&mut self) {
        let Some(state) = self.parked.take() else {
            return;
        };
        let session = self.session.as_mut().expect("Play requires a session");
        *session.world_mut() = state.world;
        self.selected = state.selected;
        self.view_mode = state.view;
        (self.game.cam_pos, self.game.cam_height) = state.camera;
        self.playing = false;
        self.reset_interaction();
        self.status = "Edit mode".into();
    }

    fn sync_game_flags(&mut self) {
        self.game.view_mode = self.view_mode;
        self.game.tool = self.tool;
        self.game.show_grid = self.show_grid;
        self.game.snap = self.snap;
        self.game.simulate = self.playing && (!self.paused || self.step_once);
        self.game.gizmos = self.view_mode == ViewMode::Scene && !self.playing;
        self.game.selected = if self.playing { None } else { self.selected };
        self.game.plugin_update = self.plugin.as_ref().map(|p| p.update_fn());
    }
}

fn load_game_crate(project_root: &Path) -> String {
    let path = project_root.join("project.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return "sample_game".into();
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return "sample_game".into();
    };
    v.get("game_crate")
        .and_then(|x| x.as_str())
        .unwrap_or("sample_game")
        .to_string()
}

fn object_label(world: &World, id: GameObjectId) -> String {
    world
        .get_component::<Name>(id)
        .map(|n| n.0.clone())
        .unwrap_or_else(|| format!("{id:?}"))
}

fn walk_hierarchy(
    world: &World,
    id: GameObjectId,
    depth: u32,
    collapsed: &HashSet<GameObjectId>,
    out: &mut Vec<HierRow>,
) {
    let mut kids: Vec<_> = world.children(id).collect();
    kids.sort_by(|a, b| object_label(world, *a).cmp(&object_label(world, *b)));
    let has_children = !kids.is_empty();
    out.push(HierRow {
        id,
        name: object_label(world, id),
        depth,
        has_children,
    });
    if has_children && !collapsed.contains(&id) {
        for kid in kids {
            walk_hierarchy(world, kid, depth + 1, collapsed, out);
        }
    }
}

fn list_image_assets(project_root: &Path) -> Vec<String> {
    let assets = project_root.join("assets");
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&assets) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
            if let Ok(rel) = path.strip_prefix(project_root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

fn preload_project_assets(project_root: &Path) -> Result<HashMap<PathBuf, Vec<u8>>, String> {
    let mut files = HashMap::new();
    let assets = project_root.join("assets");
    let entries =
        std::fs::read_dir(&assets).map_err(|e| format!("list {}: {e}", assets.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let rel = path
            .strip_prefix(project_root)
            .map_err(|_| "asset outside project".to_string())?;
        let key = PathBuf::from(rel.to_string_lossy().replace('\\', "/"));
        let bytes = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        files.insert(key, bytes);
    }
    Ok(files)
}

fn with_session(core: &mut EditorCore, f: impl FnOnce(&mut Session, &mut ScenePreview)) {
    let Some(mut session) = core.session.take() else {
        return;
    };
    f(&mut session, &mut core.game);
    core.session = Some(session);
}

fn capture_edit_snapshot(core: &mut EditorCore) {
    if core.playing || core.load_error.is_some() {
        return;
    }
    let Some(session) = core.session.as_ref() else {
        return;
    };
    let next = SceneFile::from_world(session.world(), &core.registry, |id| {
        session.gfx().path_for_texture(id).map(|p| p.to_path_buf())
    });
    core.history.record(&mut core.edit_snapshot, next);
}

fn restore_history(core: &mut EditorCore, redo: bool) -> Result<(), String> {
    core.require_scene()?;
    let session = core.session.as_mut().unwrap();
    core.history
        .restore(&mut core.edit_snapshot, redo, |scene| {
            apply_scene_to_session(session, scene, &core.registry)
        })?;
    core.selected = None;
    core.collapsed.clear();
    core.reset_interaction();
    Ok(())
}

fn apply_scene_to_session(
    session: &mut Session,
    scene: &SceneFile,
    registry: &ComponentRegistry,
) -> Result<(), String> {
    let mut err = None;
    session.with_context(0.0, |ctx| {
        if let Err(e) = scene.apply_to_world(ctx.world, registry, |path| ctx.gfx.load_texture(path))
        {
            err = Some(e);
        }
    });
    match err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn save_scene_file(core: &mut EditorCore) -> Result<(), String> {
    core.require_scene()?;
    capture_edit_snapshot(core);
    core.edit_snapshot.save(&core.scene_path)?;
    core.status = format!("Saved {}", core.scene_path.display());
    Ok(())
}

fn editor_target_dir(workspace_root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root.join("target"))
}

fn try_initial_plugin_load(core: &mut EditorCore) {
    let target = editor_target_dir(&core.workspace_root);
    let Some(dll) = find_cdylib(&target, &core.game_crate, editor::hot::HOST_PROFILE) else {
        core.status = format!("No {} dll yet — press Build", core.game_crate);
        return;
    };
    match copy_for_load(&dll).and_then(|p| load_plugin(&p)) {
        Ok(plugin) => {
            core.registry = registry_with_plugin(Some(&plugin));
            core.plugin = Some(plugin);
            core.status = format!("Loaded {}", core.game_crate);
        }
        Err(err) => {
            core.status = err;
            core.registry = registry_with_plugin(None);
        }
    }
}

fn request_build(core: &mut EditorCore) {
    if core.building {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    core.build_rx = Some(rx);
    core.building = true;
    core.status = format!("Building {}…", core.game_crate);
    start_build(
        core.workspace_root.clone(),
        core.game_crate.clone(),
        editor::hot::HOST_PROFILE.into(),
        tx,
    );
}

fn reload_plugin_from(core: &mut EditorCore, dll: &Path) {
    core.stop_play();
    let result = (|| -> Result<(), String> {
        let plugin = load_plugin(&copy_for_load(dll)?)?;
        let registry = registry_with_plugin(Some(&plugin));
        let snapshot = if core.load_error.is_some() {
            SceneFile::load(&core.scene_path)?
        } else {
            capture_edit_snapshot(core);
            core.edit_snapshot.clone()
        };
        let session = core.session.as_mut().ok_or("Viewport unavailable")?;
        let selected_index = session
            .world()
            .iter()
            .position(|(id, _)| Some(id) == core.selected);
        // Scene loading is transactional. Both libraries stay alive through the swap.
        apply_scene_to_session(session, &snapshot, &registry)?;
        core.selected = selected_index.and_then(|i| session.world().iter().nth(i).map(|p| p.0));
        core.game.plugin_update = None;
        core.registry = registry;
        core.plugin = Some(plugin);
        core.load_error = None;
        core.edit_snapshot = snapshot;
        core.collapsed.clear();
        core.reset_interaction();
        Ok(())
    })();
    core.status = match result {
        Ok(()) => format!("Reloaded {}", core.game_crate),
        Err(err) => format!("Reload failed: {err}"),
    };
}

fn poll_hot_reload(core: &mut EditorCore) {
    if let Some(watch) = core.source_watch.as_ref() {
        if watch.take_change() && !core.building {
            request_build(core);
        }
    }
    let Some(rx) = core.build_rx.as_ref() else {
        return;
    };
    let mut finished = None;
    while let Ok(ev) = rx.try_recv() {
        match ev {
            BuildEvent::Started => core.status = format!("Building {}…", core.game_crate),
            BuildEvent::Log(line) => {
                core.console.push(line.clone());
                if line.contains("error") || line.contains("Finished") {
                    core.status = line;
                }
            }
            BuildEvent::Finished { ok, dll, log } => {
                finished = Some((ok, dll, log));
            }
        }
    }
    if let Some((ok, dll, log)) = finished {
        core.building = false;
        core.build_rx = None;
        if ok {
            if let Some(dll) = dll {
                reload_plugin_from(core, &dll);
            } else {
                core.status = "Build ok but dll not found".into();
            }
        } else {
            let tail = log
                .lines()
                .rev()
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" | ");
            core.status = format!("Build failed: {tail}");
        }
    }
}

fn spawn_object(
    core: &mut EditorCore,
    name: &str,
    sprite_path: Option<&str>,
) -> Option<GameObjectId> {
    if core.playing {
        core.status = "Stop Play before editing".into();
        return None;
    }
    if core.session.is_none() {
        core.status = "Viewport still booting…".into();
        return None;
    }
    let pos = Vec3::new(core.game.cam_pos.x, core.game.cam_pos.y, 0.0);
    let mut spawned: Option<(GameObjectId, String)> = None;
    let mut err = None;
    with_session(core, |session, _| {
        session.with_context(0.0, |ctx| {
            let sprite = match sprite_path {
                Some(path) => match ctx.gfx.load_texture(Path::new(path)) {
                    Ok(texture) => Some(Sprite::new(texture, pos, [64.0, 64.0])),
                    Err(e) => {
                        err = Some(e);
                        None
                    }
                },
                None => None,
            };
            if sprite_path.is_some() && sprite.is_none() {
                return;
            }
            let size = if sprite.is_some() {
                [64.0, 64.0]
            } else {
                [32.0, 32.0]
            };
            let label = if name == "Empty" || name == "Sprite" {
                next_object_name(ctx.world)
            } else {
                name.to_string()
            };
            let id = ctx.world.spawn(GameObject {
                pos,
                rotation: 0.0,
                scale: [1.0, 1.0],
                parent: None,
                size,
                sprite,
                tag: 0,
            });
            ctx.world.insert(id, Name(label.clone()));
            spawned = Some((id, label));
        });
    });
    if let Some(e) = err {
        core.status = e;
        return None;
    }
    if let Some((id, label)) = spawned {
        core.selected = Some(id);
        core.bump_hier();
        capture_edit_snapshot(core);
        core.status = format!("Created {label}");
        return Some(id);
    }
    None
}

fn import_image(core: &mut EditorCore) -> Option<String> {
    if core.playing {
        core.status = "Stop Play before importing".into();
        return None;
    }
    let file = rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg"])
        .set_title("Import image into project/assets")
        .pick_file()?;
    let name = file
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| "imported.png".into());
    let dest = core.project_root.join("assets").join(&name);
    if let Err(err) = std::fs::create_dir_all(core.project_root.join("assets")) {
        core.status = format!("mkdir assets: {err}");
        return None;
    }
    if let Err(err) = std::fs::copy(&file, &dest) {
        core.status = format!("copy failed: {err}");
        return None;
    }
    let rel = dest
        .strip_prefix(&core.project_root)
        .unwrap_or(&dest)
        .to_string_lossy()
        .replace('\\', "/");
    let mut load_err = None;
    with_session(core, |session, _| {
        session.with_context(0.0, |ctx| {
            if let Err(err) = ctx.gfx.load_texture(Path::new(&rel)) {
                load_err = Some(err);
            }
        });
    });
    if let Some(err) = load_err {
        core.status = err;
        return None;
    }
    core.asset_files = list_image_assets(&core.project_root);
    core.status = format!("Imported {rel}");
    Some(rel)
}

#[derive(Clone)]
struct Shared(Arc<Mutex<EditorCore>>);

impl Shared {
    fn new(project_root: PathBuf, workspace_root: PathBuf) -> Self {
        Self(Arc::new(Mutex::new(EditorCore::new(
            project_root,
            workspace_root,
        ))))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, EditorCore> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Clone, Copy)]
struct TransformSignals {
    name: RwSignal<String>,
    sprite: RwSignal<String>,
    parent: RwSignal<String>,
    pos_x: RwSignal<f32>,
    pos_y: RwSignal<f32>,
    pos_z: RwSignal<f32>,
    rot: RwSignal<f32>,
    scale_x: RwSignal<f32>,
    scale_y: RwSignal<f32>,
    size_w: RwSignal<f32>,
    size_h: RwSignal<f32>,
    tag: RwSignal<u32>,
    components: RwSignal<Vec<String>>,
    search: RwSignal<String>,
    tool: RwSignal<u8>,
    view_mode: RwSignal<u8>,
    snap: RwSignal<bool>,
    playing: RwSignal<bool>,
    paused: RwSignal<bool>,
    log: RwSignal<Vec<String>>,
    add_open: RwSignal<bool>,
}

struct Viewport {
    shared: Shared,
    hier_rev: RwSignal<u64>,
    selected: RwSignal<Option<GameObjectId>>,
    inspector: TransformSignals,
    status: RwSignal<String>,
    assets: RwSignal<Vec<String>>,
    last_hier: u64,
    last_status: String,
}

impl SurfaceRenderer for Viewport {
    fn format(&self) -> wgpu::TextureFormat {
        wgpu::TextureFormat::Rgba8Unorm
    }

    fn intrinsic(&self) -> SurfaceIntrinsic {
        SurfaceIntrinsic::ratio(16.0 / 9.0)
    }

    fn render(&mut self, cx: &mut SurfaceRenderCx<'_>) {
        let width = cx.size.width.max(1);
        let height = cx.size.height.max(1);
        let mut core = self.shared.lock();

        if core.session.is_none() {
            match Session::with_device(
                cx.device.clone(),
                cx.queue.clone(),
                self.format(),
                width,
                height,
            ) {
                Ok(mut session) => match preload_project_assets(&core.project_root) {
                    Ok(files) => {
                        session.install_assets(files, true);
                        try_initial_plugin_load(&mut core);
                        session.boot(&mut core.game);
                        let loaded = SceneFile::load(&core.scene_path).and_then(|scene| {
                            apply_scene_to_session(&mut session, &scene, &core.registry)?;
                            Ok(scene)
                        });
                        match loaded {
                            Ok(scene) => {
                                core.edit_snapshot = scene;
                                core.selected = session
                                    .world()
                                    .iter()
                                    .find(|(_, o)| o.parent.is_none())
                                    .map(|(id, _)| id);
                            }
                            Err(err) => {
                                core.console.push(err.clone());
                                core.load_error = Some(err.clone());
                                core.status = err;
                            }
                        }
                        let src = core
                            .workspace_root
                            .join("games")
                            .join(&core.game_crate)
                            .join("src");
                        core.source_watch = SourceWatch::spawn(src).ok();
                        if core.plugin.is_none() {
                            request_build(&mut core);
                        }
                        session.with_context(0.0, |ctx| core.game.apply_camera(ctx));
                        core.session = Some(session);
                        core.bump_hier();
                        core.boot_notified = false;
                    }
                    Err(err) => {
                        core.status = err;
                        return;
                    }
                },
                Err(err) => {
                    core.status = err;
                    return;
                }
            }
        }

        poll_hot_reload(&mut core);
        if !core.game.plugin_ok {
            core.stop_play();
            core.status = "Plugin panicked — stopped".into();
            core.game.plugin_ok = true;
        }
        core.sync_game_flags();

        if !core.boot_notified || core.hier_rev != self.last_hier {
            core.boot_notified = true;
            self.last_hier = core.hier_rev;
            self.hier_rev.set(core.hier_rev);
            self.selected.set(core.selected);
            self.status.set(core.status.clone());
            self.last_status = core.status.clone();
            self.assets.set(core.asset_files.clone());
            sync_inspector_from_core(&core, self.inspector);
        } else if self.last_status != core.status {
            self.last_status = core.status.clone();
            self.status.set(core.status.clone());
        }
        if core.console.last() != Some(&core.status) {
            let line = core.status.clone();
            core.console.push(line);
        }
        if core.console.len() > 200 {
            let excess = core.console.len() - 200;
            core.console.drain(..excess);
        }
        if self
            .inspector
            .log
            .with_untracked(|lines| *lines != core.console)
        {
            self.inspector.log.set(core.console.clone());
        }
        self.inspector.paused.set(core.paused);
        self.inspector.playing.set(core.playing);
        self.inspector.tool.set(match core.tool {
            ToolMode::Move => 0,
            ToolMode::Rotate => 1,
            ToolMode::Scale => 2,
        });
        self.inspector.view_mode.set(match core.view_mode {
            ViewMode::Scene => 0,
            ViewMode::Game => 1,
        });
        self.inspector.snap.set(core.snap);
        self.inspector.search.set(core.search.clone());
        self.inspector.add_open.set(core.add_menu_open);

        let Some(mut session) = core.session.take() else {
            return;
        };
        let size = session.fb_size();
        if (size[0] as u32) != width || (size[1] as u32) != height {
            session.resize(width, height);
        }
        let dt = if core.step_once {
            Some(1.0 / 60.0)
        } else if core.paused {
            Some(0.0)
        } else {
            None
        };
        core.step_once = false;
        session.step(&mut core.game, dt);
        session.present_to_texture(cx.texture);
        core.session = Some(session);
        // Refresh transform while playing / gizmo dragging.
        if core.playing || core.gizmo_drag.is_some() || core.obj_drag.is_some() {
            sync_inspector_from_core(&core, self.inspector);
        }
        cx.request_animation_frame();
    }
}

fn sync_inspector_from_core(core: &EditorCore, s: TransformSignals) {
    let Some(id) = core.selected else {
        s.name.set(String::new());
        s.sprite.set(String::new());
        s.parent.set(String::new());
        s.components.set(Vec::new());
        return;
    };
    s.name.set(core.object_name(id));
    if let Some(session) = core.session.as_ref() {
        if let Some(object) = session.world().get(id) {
            s.pos_x.set(object.pos.x);
            s.pos_y.set(object.pos.y);
            s.pos_z.set(object.pos.z);
            s.rot.set(object.rotation.to_degrees());
            s.scale_x.set(object.scale[0]);
            s.scale_y.set(object.scale[1]);
            s.size_w.set(object.size[0]);
            s.size_h.set(object.size[1]);
            s.tag.set(object.tag);
            let parent = match object.parent {
                Some(p) => object_label(session.world(), p),
                None => "(root)".into(),
            };
            s.parent.set(parent);
            let sprite = object
                .sprite
                .as_ref()
                .and_then(|sp| session.gfx().path_for_texture(sp.texture))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            s.sprite.set(sprite);
        }
    }
    s.components.set(
        core.component_names_on(id)
            .into_iter()
            .map(|n| n.to_string())
            .collect(),
    );
}

fn mutate_selected(
    core: &mut EditorCore,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
    f: impl FnOnce(&mut EditorCore) -> String,
) {
    if core.playing {
        core.status = "Stop Play before editing".into();
        status.set(core.status.clone());
        return;
    }
    let msg = f(core);
    capture_edit_snapshot(core);
    core.bump_hier();
    core.status = msg;
    status.set(core.status.clone());
    hier_rev.set(core.hier_rev);
    sync_inspector_from_core(core, inspector);
}

fn do_delete(core: &mut EditorCore) -> String {
    let Some(id) = core.selected else {
        return "Nothing selected".into();
    };
    let name = core.object_name(id);
    let mut ok = false;
    with_session(core, |session, _| {
        ok = delete_object(session.world_mut(), id);
    });
    if ok {
        core.selected = None;
        if core.row_menu == Some(id) {
            core.row_menu = None;
        }
        format!("Deleted {name}")
    } else {
        "Delete failed".into()
    }
}

fn do_duplicate(core: &mut EditorCore) -> String {
    let Some(id) = core.selected else {
        return "Nothing selected".into();
    };
    let mut new_id = None;
    with_session(core, |session, _| {
        new_id = duplicate_object(session.world_mut(), id);
    });
    match new_id {
        Some(id) => {
            core.selected = Some(id);
            format!("Duplicated {}", core.object_name(id))
        }
        None => "Duplicate failed".into(),
    }
}

fn do_focus(core: &mut EditorCore) -> String {
    let Some(id) = core.selected else {
        return "Nothing selected".into();
    };
    let mut focused = false;
    with_session(core, |session, game| {
        if let Some(pos) = session.world().world_pos(id) {
            game.focus_on(pos);
            focused = true;
        }
    });
    if focused {
        "Focused".into()
    } else {
        "Focus failed".into()
    }
}

fn do_unparent(core: &mut EditorCore) -> String {
    let Some(id) = core.selected else {
        return "Nothing selected".into();
    };
    let mut ok = false;
    with_session(core, |session, _| {
        ok = reparent_object(session.world_mut(), id, None);
    });
    if ok {
        "Unparented".into()
    } else {
        "Unparent failed".into()
    }
}

fn select_object(
    core: &mut EditorCore,
    id: Option<GameObjectId>,
    selected: RwSignal<Option<GameObjectId>>,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
) {
    core.selected = id;
    core.add_menu_open = false;
    selected.set(id);
    sync_inspector_from_core(core, inspector);
    hier_rev.set(core.hier_rev);
}

fn toggle_play(
    shared: &Shared,
    selected: RwSignal<Option<GameObjectId>>,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) {
    let mut core = shared.lock();
    if core.playing {
        core.stop_play();
    } else if let Err(err) = core.start_play() {
        core.status = err;
    }
    status.set(core.status.clone());
    let sel = core.selected;
    select_object(&mut core, sel, selected, inspector, hier_rev);
}

fn set_transform_f32(core: &mut EditorCore, key: &str, value: f32) {
    let Some(id) = core.selected else {
        return;
    };
    with_session(core, |session, _| {
        if let Some(object) = session.world_mut().get_mut(id) {
            match key {
                "pos_x" => object.pos.x = value,
                "pos_y" => object.pos.y = value,
                "pos_z" => object.pos.z = value,
                "rot" => object.rotation = value.to_radians(),
                "scale_x" => object.scale[0] = value.max(0.05),
                "scale_y" => object.scale[1] = value.max(0.05),
                "size_w" => {
                    object.size[0] = value.max(1.0);
                    if let Some(sprite) = object.sprite.as_mut() {
                        sprite.size[0] = object.size[0];
                    }
                }
                "size_h" => {
                    object.size[1] = value.max(1.0);
                    if let Some(sprite) = object.sprite.as_mut() {
                        sprite.size[1] = object.size[1];
                    }
                }
                "tag" => object.tag = value.max(0.0) as u32,
                _ => {}
            }
        }
    });
}

fn nudge_transform(core: &mut EditorCore, key: &str, delta: f32) {
    let Some(id) = core.selected else {
        return;
    };
    with_session(core, |session, _| {
        if let Some(object) = session.world_mut().get_mut(id) {
            match key {
                "pos_x" => object.pos.x += delta,
                "pos_y" => object.pos.y += delta,
                "pos_z" => object.pos.z += delta,
                "rot" => object.rotation += delta.to_radians(),
                "scale_x" => object.scale[0] = (object.scale[0] + delta).max(0.05),
                "scale_y" => object.scale[1] = (object.scale[1] + delta).max(0.05),
                "size_w" => {
                    object.size[0] = (object.size[0] + delta).max(1.0);
                    if let Some(sprite) = object.sprite.as_mut() {
                        sprite.size[0] = object.size[0];
                    }
                }
                "size_h" => {
                    object.size[1] = (object.size[1] + delta).max(1.0);
                    if let Some(sprite) = object.sprite.as_mut() {
                        sprite.size[1] = object.size[1];
                    }
                }
                "tag" => {
                    let next = object.tag as i32 + delta as i32;
                    object.tag = next.max(0) as u32;
                }
                _ => {}
            }
        }
    });
}

fn apply_component_value(core: &mut EditorCore, name: &str, value: &Value) -> Result<(), String> {
    let Some(id) = core.selected else {
        return Err("Nothing selected".into());
    };
    let Some(ty) = core.registry.get(name).cloned() else {
        return Err(format!("Unknown component {name}"));
    };
    let mut err = None;
    with_session(core, |session, _| {
        if let Err(e) = (ty.apply)(session.world_mut(), id, value) {
            err = Some(e);
        }
    });
    match err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn commit_edit(core: &mut EditorCore) {
    let Some((target, buf)) = core.edit.take() else {
        return;
    };
    match target {
        EditTarget::Transform(key) => {
            if let Some(v) = parse_number_buffer(&buf) {
                set_transform_f32(core, key, v as f32);
                capture_edit_snapshot(core);
            }
        }
        EditTarget::Component {
            name,
            path,
            vec_index,
        } => {
            if let Some(mut root) =
                core.capture_component(core.selected.unwrap_or(GameObjectId::from_raw(0, 0)), &name)
            {
                let result = if let Some(idx) = vec_index {
                    parse_number_buffer(&buf)
                        .ok_or_else(|| "bad number".into())
                        .and_then(|v| set_vec_axis(&root, &path, idx, v))
                } else if buf == "true" || buf == "false" {
                    set_path(&root, &path, Value::Bool(buf == "true"))
                } else if let Some(v) = parse_number_buffer(&buf) {
                    set_path(&root, &path, json!(v))
                } else {
                    set_path(&root, &path, Value::String(buf.clone()))
                };
                match result {
                    Ok(v) => {
                        root = v;
                        if let Err(e) = apply_component_value(core, &name, &root) {
                            core.status = e;
                        } else {
                            capture_edit_snapshot(core);
                        }
                    }
                    Err(e) => core.status = e,
                }
            }
        }
        EditTarget::Rename(id) => {
            let name = buf.trim();
            if !name.is_empty() {
                with_session(core, |session, _| {
                    rename_object(session.world_mut(), id, name);
                });
                capture_edit_snapshot(core);
                core.bump_hier();
            }
        }
        EditTarget::Search => {
            core.search = buf;
            core.bump_hier();
        }
    }
}

fn handle_edit_key(core: &mut EditorCore, cx: &EventCx<'_, events::KeyDown>) -> bool {
    let Some((target, mut buf)) = core.edit.clone() else {
        return false;
    };
    match &cx.key {
        Key::Named(NamedKey::Enter) => {
            core.edit = Some((target, buf));
            commit_edit(core);
            return true;
        }
        Key::Named(NamedKey::Escape) => {
            core.edit = None;
            return true;
        }
        Key::Named(NamedKey::Backspace) => {
            buf.pop();
            core.edit = Some((target, buf));
            return true;
        }
        _ => {
            if let Some(text) = cx.key.inserted_text() {
                for ch in text.chars() {
                    match &target {
                        EditTarget::Transform(_)
                        | EditTarget::Component {
                            vec_index: Some(_), ..
                        } => {
                            if ch.is_ascii_digit() || ch == '.' || ch == '-' {
                                buf.push(ch);
                            }
                        }
                        EditTarget::Component {
                            vec_index: None, ..
                        }
                        | EditTarget::Rename(_)
                        | EditTarget::Search => buf.push(ch),
                    }
                }
                if matches!(target, EditTarget::Search) {
                    core.search = buf.clone();
                    core.bump_hier();
                }
                core.edit = Some((target, buf));
                return true;
            }
        }
    }
    false
}

fn pick_object(core: &EditorCore, world_x: f32, world_y: f32) -> Option<GameObjectId> {
    let session = core.session.as_ref()?;
    let world = session.world();
    let mut best = None;
    let mut best_d2 = f32::MAX;
    for (id, object) in world.iter() {
        let Some((pos, _, scale)) = world.draw_pose(id) else {
            continue;
        };
        let hw = (object.size[0] * scale[0]).abs() * 0.5;
        let hh = (object.size[1] * scale[1]).abs() * 0.5;
        let hit_w = hw.max(8.0);
        let hit_h = hh.max(8.0);
        if (world_x - pos.x).abs() <= hit_w && (world_y - pos.y).abs() <= hit_h {
            let d2 = (pos.x - world_x).powi(2) + (pos.y - world_y).powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best = Some(id);
            }
        }
    }
    best
}

fn selected_world_pose(core: &EditorCore) -> Option<(GameObjectId, Vec3, f32, [f32; 2])> {
    let id = core.selected?;
    let session = core.session.as_ref()?;
    let (pos, rot, scale) = session.world().draw_pose(id)?;
    Some((id, pos, rot, scale))
}

fn screen_to_world(core: &EditorCore, px: f32, py: f32) -> Option<Vec3> {
    let session = core.session.as_ref()?;
    let fb = session.fb_size();
    Some(session.camera().screen_to_world([px, py], fb[0], fb[1]))
}

fn apply_hier_drop(core: &mut EditorCore, drag: GameObjectId, target: Option<GameObjectId>) {
    let action = {
        let Some(session) = core.session.as_ref() else {
            return;
        };
        let world = session.world();
        drop_action(drag, target, |child, parent| {
            world.would_cycle(child, parent)
        })
    };
    match action {
        DropAction::Reject => {
            core.status = "Cannot reparent (cycle)".into();
        }
        DropAction::MakeRoot { child } => {
            let mut ok = false;
            with_session(core, |session, _| {
                ok = reparent_object(session.world_mut(), child, None);
            });
            core.status = if ok {
                "Moved to root".into()
            } else {
                "Unparent failed".into()
            };
            capture_edit_snapshot(core);
            core.bump_hier();
        }
        DropAction::Reparent { child, parent } => {
            let mut ok = false;
            with_session(core, |session, _| {
                ok = reparent_object(session.world_mut(), child, Some(parent));
            });
            core.status = if ok {
                format!("Parented under {}", core.object_name(parent))
            } else {
                "Reparent failed".into()
            };
            capture_edit_snapshot(core);
            core.bump_hier();
        }
    }
}

#[component]
fn EditorApp() -> impl IntoView {
    let project_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("project");
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let shared = Shared::new(project_root, workspace_root);
    let selected = RwSignal::new(None::<GameObjectId>);
    let status = RwSignal::new("Edit mode".to_string());
    let hier_rev = RwSignal::new(0u64);
    let assets = RwSignal::new({
        let core = shared.lock();
        core.asset_files.clone()
    });
    let inspector = TransformSignals {
        name: RwSignal::new(String::new()),
        sprite: RwSignal::new(String::new()),
        parent: RwSignal::new(String::new()),
        pos_x: RwSignal::new(0.0),
        pos_y: RwSignal::new(0.0),
        pos_z: RwSignal::new(0.0),
        rot: RwSignal::new(0.0),
        scale_x: RwSignal::new(1.0),
        scale_y: RwSignal::new(1.0),
        size_w: RwSignal::new(32.0),
        size_h: RwSignal::new(32.0),
        tag: RwSignal::new(0),
        components: RwSignal::new(Vec::new()),
        search: RwSignal::new(String::new()),
        tool: RwSignal::new(0),
        view_mode: RwSignal::new(0),
        snap: RwSignal::new(true),
        playing: RwSignal::new(false),
        paused: RwSignal::new(false),
        log: RwSignal::new(Vec::new()),
        add_open: RwSignal::new(false),
    };

    let viewport = Viewport {
        shared: shared.clone(),
        hier_rev,
        selected,
        inspector,
        status,
        assets,
        last_hier: u64::MAX,
        last_status: String::new(),
    };

    let surface_ref = zgui::view::NodeRef::new();
    let local_cursor = move |x: f32, y: f32| {
        let bounds = surface_ref.window_bounds()?;
        let scale = surface_ref.scale();
        Some((x * scale - bounds.origin.x.0, y * scale - bounds.origin.y.0))
    };
    let shared_ptr = shared.clone();
    let on_down = move |cx: &mut EventCx<'_, events::PointerDown>| {
        let mut core = shared_ptr.lock();
        let Some((px, py)) = local_cursor(cx.position.x.0, cx.position.y.0) else {
            return;
        };
        if let Some(session) = core.session.as_mut() {
            session.input_mut().cursor_moved(px, py);
            session.input_mut().pointer_event(true);
        }
        if core.playing || core.view_mode != ViewMode::Scene {
            return;
        }
        let Some(world) = screen_to_world(&core, px, py) else {
            return;
        };
        if let Some((id, pos, _, _)) = selected_world_pose(&core) {
            let layout = GizmoLayout::for_camera(pos, core.game.cam_height);
            if let Some(handle) = layout.hit_test(core.tool, world) {
                let start_angle = (world.y - pos.y).atan2(world.x - pos.x);
                let Some(object) = core.session.as_ref().and_then(|s| s.world().get(id)) else {
                    return;
                };
                let (local_scale, local_rot) = (object.scale, object.rotation);
                core.gizmo_drag = Some(GizmoDrag {
                    handle,
                    start: world,
                    start_pos: pos,
                    start_scale: local_scale,
                    start_angle,
                    start_rot: local_rot,
                });
                cx.capture_pointer();
                return;
            }
        }
        if let Some(id) = pick_object(&core, world.x, world.y) {
            core.selected = Some(id);
            selected.set(Some(id));
            sync_inspector_from_core(&core, inspector);
            core.obj_drag = Some(ObjDrag { id });
            cx.capture_pointer();
        }
    };

    let shared_move = shared.clone();
    let on_move = move |cx: &mut EventCx<'_, events::PointerMove>| {
        let mut core = shared_move.lock();
        let Some((px, py)) = local_cursor(cx.position.x.0, cx.position.y.0) else {
            return;
        };
        if let Some(session) = core.session.as_mut() {
            session.input_mut().cursor_moved(px, py);
        }
        if core.playing || core.view_mode != ViewMode::Scene {
            return;
        }
        let Some(world) = screen_to_world(&core, px, py) else {
            return;
        };
        if let Some(drag) = core.gizmo_drag.take() {
            let Some(id) = core.selected else {
                return;
            };
            let delta = Vec3::new(world.x - drag.start.x, world.y - drag.start.y, 0.0);
            let snap = core.snap;
            with_session(&mut core, |session, game| {
                match drag.handle {
                    Handle::MoveX | Handle::MoveY | Handle::MoveFree => {
                        // Move in world, bake through parent.
                        let parent = session.world().get(id).and_then(|o| o.parent);
                        let _ = session.world_mut().set_parent(id, None, true);
                        if let Some(object) = session.world_mut().get_mut(id) {
                            let next = apply_move(drag.handle, drag.start_pos, delta);
                            let mut result = snap_pos(next, 16.0, snap);
                            if drag.handle == Handle::MoveX {
                                result.y = drag.start_pos.y;
                            }
                            if drag.handle == Handle::MoveY {
                                result.x = drag.start_pos.x;
                            }
                            object.pos = result;
                        }
                        let _ = session.world_mut().set_parent(id, parent, true);
                    }
                    Handle::Rotate => {
                        let Some(pos) = session.world().world_pos(id) else {
                            return;
                        };
                        let cur = (world.y - pos.y).atan2(world.x - pos.x);
                        if let Some(object) = session.world_mut().get_mut(id) {
                            let next = apply_rotate(drag.start_rot, drag.start_angle, cur);
                            object.rotation = snap_rot(next, 15.0, snap);
                        }
                    }
                    Handle::ScaleX | Handle::ScaleY | Handle::ScaleUniform => {
                        let layout = GizmoLayout::for_camera(
                            session.world().world_pos(id).unwrap_or(Vec3::ZERO),
                            game.cam_height,
                        );
                        if let Some(object) = session.world_mut().get_mut(id) {
                            let stepped =
                                apply_scale(drag.handle, drag.start_scale, delta, layout.axis_len);
                            object.scale = snap_scale(stepped, 0.1, snap);
                        }
                    }
                }
            });
            core.gizmo_drag = Some(drag);
            sync_inspector_from_core(&core, inspector);
            return;
        }
        let Some(drag) = core.obj_drag else {
            return;
        };
        let snap = core.snap;
        with_session(&mut core, |session, _| {
            let parent = session.world().get(drag.id).and_then(|o| o.parent);
            let _ = session.world_mut().set_parent(drag.id, None, true);
            if let Some(object) = session.world_mut().get_mut(drag.id) {
                let next = if snap {
                    snap_pos(Vec3::new(world.x, world.y, object.pos.z), 16.0, true)
                } else {
                    Vec3::new(world.x, world.y, object.pos.z)
                };
                object.pos = next;
            }
            let _ = session.world_mut().set_parent(drag.id, parent, true);
        });
        sync_inspector_from_core(&core, inspector);
    };

    let shared_up = shared.clone();
    let on_up = move |cx: &mut EventCx<'_, events::PointerUp>| {
        let mut core = shared_up.lock();
        let Some((px, py)) = local_cursor(cx.position.x.0, cx.position.y.0) else {
            return;
        };
        if let Some(session) = core.session.as_mut() {
            session.input_mut().cursor_moved(px, py);
            session.input_mut().pointer_event(false);
        }
        if core.gizmo_drag.take().is_some() || core.obj_drag.take().is_some() {
            capture_edit_snapshot(&mut core);
            cx.release_pointer();
        }
    };

    let shared_hier = shared.clone();
    let hierarchy = move || {
        let _ = hier_rev.get();
        let (list, collapsed, renaming, menu) = {
            let core = shared_hier.lock();
            (
                core.hierarchy_rows(),
                core.collapsed.clone(),
                core.edit.clone(),
                core.row_menu,
            )
        };
        list.into_iter()
            .map(|row| {
                let shared_twist = shared_hier.clone();
                let shared_sel = shared_hier.clone();
                let shared_menu = shared_hier.clone();
                let shared_drag = shared_hier.clone();
                let shared_drop = shared_hier.clone();
                let shared_rename = shared_hier.clone();
                let id = row.id;
                let has_children = row.has_children;
                let expanded = has_children && !collapsed.contains(&id);
                let label = row.name.clone();
                let pad = "  ".repeat(row.depth as usize);
                let twist = if !has_children {
                    " "
                } else if expanded {
                    "v"
                } else {
                    ">"
                };
                let is_renaming = matches!(
                    &renaming,
                    Some((EditTarget::Rename(rid), _)) if *rid == id
                );
                let rename_buf = if let Some((EditTarget::Rename(rid), buf)) = &renaming {
                    if *rid == id {
                        buf.clone()
                    } else {
                        label.clone()
                    }
                } else {
                    label.clone()
                };
                let show_menu = menu == Some(id);
                view! {
                    column {
                        row(
                            class = "row-item",
                            class:selected = move || selected.get() == Some(id),
                            on:pointer_down = move |cx: &mut EventCx<'_, events::PointerDown>| {
                                let mut core = shared_drag.lock();
                                core.hier_drag = Some(id);
                                cx.capture_pointer();
                            },
                            on:pointer_up = move |_: &mut EventCx<'_, events::PointerUp>| {
                                let mut core = shared_drop.lock();
                                if let Some(drag) = core.hier_drag.take() {
                                    if drag != id {
                                        apply_hier_drop(&mut core, drag, Some(id));
                                        hier_rev.set(core.hier_rev);
                                        status.set(core.status.clone());
                                    }
                                }
                            },
                        ) {
                            control(
                                class = "twist",
                                on:click = move |_: &mut EventCx<'_, events::Click>| {
                                    if !has_children {
                                        return;
                                    }
                                    let mut core = shared_twist.lock();
                                    if !core.collapsed.remove(&id) {
                                        core.collapsed.insert(id);
                                    }
                                    core.bump_hier();
                                    hier_rev.set(core.hier_rev);
                                }
                            ) {{twist}}
                            control(
                                on:click = move |_: &mut EventCx<'_, events::Click>| {
                                    let mut core = shared_sel.lock();
                                    select_object(
                                        &mut core,
                                        Some(id),
                                        selected,
                                        inspector,
                                        hier_rev,
                                    );
                                },
                                on:double_click = move |_: &mut EventCx<'_, events::DoubleClick>| {
                                    let mut core = shared_rename.lock();
                                    let name = core.object_name(id);
                                    core.edit = Some((EditTarget::Rename(id), name));
                                    core.bump_hier();
                                    hier_rev.set(core.hier_rev);
                                }
                            ) {{
                                if is_renaming {
                                    format!("{pad}{rename_buf}|")
                                } else {
                                    format!("{pad}{label}")
                                }
                            }}
                            control(
                                class = "tool dim",
                                on:click = move |_: &mut EventCx<'_, events::Click>| {
                                    let mut core = shared_menu.lock();
                                    if core.row_menu == Some(id) {
                                        core.row_menu = None;
                                    } else {
                                        core.row_menu = Some(id);
                                    }
                                    core.bump_hier();
                                    hier_rev.set(core.hier_rev);
                                }
                            ) {"…"}
                        }
                        {if show_menu {
                            Some(AnyView::new(row_menu_view(
                                shared_hier.clone(),
                                id,
                                selected,
                                inspector,
                                hier_rev,
                                status,
                            )))
                        } else {
                            None
                        }}
                    }
                }
            })
            .collect::<Vec<_>>()
    };

    let shared_assets = shared.clone();
    let asset_rows = move || {
        let list = assets.get();
        list.into_iter()
            .map(|path| {
                let shared = shared_assets.clone();
                let path_click = path.clone();
                let label = path.clone();
                view! {
                    control(
                        class = "row-item",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared.lock();
                            if core.playing {
                                return;
                            }
                            if let Some(id) = core.selected {
                                with_session(&mut core, |session, _| {
                                    session.with_context(0.0, |ctx| {
                                        if let Ok(tex) =
                                            ctx.gfx.load_texture(Path::new(&path_click))
                                        {
                                            if let Some(object) = ctx.world.get_mut(id) {
                                                let size = if object.size[0] <= 0.0 {
                                                    [64.0, 64.0]
                                                } else {
                                                    object.size
                                                };
                                                object.size = size;
                                                object.sprite =
                                                    Some(Sprite::new(tex, object.pos, size));
                                            }
                                        }
                                    });
                                });
                                capture_edit_snapshot(&mut core);
                                core.status = format!("Assigned {path_click}");
                                sync_inspector_from_core(&core, inspector);
                                status.set(core.status.clone());
                            } else {
                                spawn_object(&mut core, "Sprite", Some(&path_click));
                                let sel = core.selected;
                                select_object(&mut core, sel, selected, inspector, hier_rev);
                                status.set(core.status.clone());
                            }
                            hier_rev.set(core.hier_rev);
                        }
                    ) {{label}}
                }
            })
            .collect::<Vec<_>>()
    };

    let history_owner = shared.clone();
    let navigate = move |redo: bool| {
        let mut core = history_owner.lock();
        core.status = match restore_history(&mut core, redo) {
            Ok(()) if redo => "Redone".into(),
            Ok(()) => "Undone".into(),
            Err(err) => err,
        };
        status.set(core.status.clone());
        selected.set(core.selected);
        hier_rev.set(core.hier_rev);
        sync_inspector_from_core(&core, inspector);
    };
    let undo = navigate.clone();
    let redo = navigate.clone();
    let shared_keys = shared.clone();
    let on_key_down = move |cx: &mut EventCx<'_, events::KeyDown>| {
        let mut core = shared_keys.lock();
        if handle_edit_key(&mut core, cx) {
            sync_inspector_from_core(&core, inspector);
            hier_rev.set(core.hier_rev);
            status.set(core.status.clone());
            return;
        }
        let PhysicalKey::Code(code) = cx.physical else {
            return;
        };
        if core.edit.is_some() {
            return;
        }
        match code {
            KeyCode::KeyZ | KeyCode::KeyY if cx.modifiers.contains(Modifiers::CONTROL) => {
                drop(core);
                navigate(code == KeyCode::KeyY || cx.modifiers.contains(Modifiers::SHIFT));
            }
            KeyCode::KeyW => {
                core.tool = ToolMode::Move;
            }
            KeyCode::KeyE => {
                core.tool = ToolMode::Rotate;
            }
            KeyCode::KeyR => {
                core.tool = ToolMode::Scale;
            }
            KeyCode::Delete | KeyCode::Backspace => {
                mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                    let msg = do_delete(c);
                    selected.set(c.selected);
                    msg
                });
            }
            KeyCode::KeyS if cx.modifiers.contains(Modifiers::CONTROL) => {
                if let Err(e) = save_scene_file(&mut core) {
                    core.status = e;
                }
                status.set(core.status.clone());
            }
            KeyCode::KeyD if cx.modifiers.contains(Modifiers::CONTROL) => {
                mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                    let msg = do_duplicate(c);
                    selected.set(c.selected);
                    msg
                });
            }
            KeyCode::KeyF => {
                mutate_selected(&mut core, inspector, hier_rev, status, do_focus);
            }
            _ => {}
        }
    };

    let shared_play = shared.clone();
    let shared_save = shared.clone();
    let shared_build = shared.clone();
    let shared_empty = shared.clone();
    let shared_sprite = shared.clone();
    let shared_import = shared.clone();
    let shared_dup = shared.clone();
    let shared_del = shared.clone();
    let shared_focus = shared.clone();
    let shared_tool_m = shared.clone();
    let shared_tool_r = shared.clone();
    let shared_tool_s = shared.clone();
    let shared_snap = shared.clone();
    let layout = RwSignal::new(Layout::load());
    let menu = RwSignal::new(0u8);
    let shared_scene = shared.clone();
    let shared_game = shared.clone();
    let shared_pause = shared.clone();
    let shared_step = shared.clone();
    let shared_search = shared.clone();
    let shared_plus = shared.clone();
    let shared_panel_drop = shared.clone();

    view! {
        column(
            class = "shell",
            tabindex = Focus::Sequential,
            on:key_down = on_key_down,
        ) {
            row(class = "menubar") {
                text(class = "brand") {"BETON"}
                control(class = "tool dim", class:on = move || menu.get() == 1, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    menu.set(if menu.get_untracked() == 1 { 0 } else { 1 });
                }) {"File"}
                control(class = "tool dim", class:on = move || menu.get() == 2, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    menu.set(if menu.get_untracked() == 2 { 0 } else { 2 });
                }) {"Edit"}
                control(class = "tool dim", class:on = move || menu.get() == 3, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    menu.set(if menu.get_untracked() == 3 { 0 } else { 3 });
                }) {"Assets"}
                control(class = "tool dim", class:on = move || menu.get() == 4, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    menu.set(if menu.get_untracked() == 4 { 0 } else { 4 });
                }) {"GameObject"}
                control(class = "tool dim", class:on = move || menu.get() == 5, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    menu.set(if menu.get_untracked() == 5 { 0 } else { 5 });
                }) {"Window"}
                row(class = "space") {}
                text(class = "hint") {"Main.scene"}
            }
            row(class = "toolbar", class:hidden = move || menu.get() == 0) {
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 1,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_save.lock();
                        match save_scene_file(&mut core) {
                            Ok(()) => status.set(core.status.clone()),
                            Err(err) => {
                                core.status = err.clone();
                                status.set(err);
                            }
                        }
                    }
                ) {"Save"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 1,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_build.lock();
                        request_build(&mut core);
                        status.set(core.status.clone());
                    }
                ) {"Build"}
                control(class = "tool dim", class:hidden = move || menu.get() != 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| { menu.set(0); undo(false); }
                ) {"Undo  Ctrl+Z"}
                control(class = "tool dim", class:hidden = move || menu.get() != 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| { menu.set(0); redo(true); }
                ) {"Redo  Ctrl+Y"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_dup.lock();
                        mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                            let msg = do_duplicate(c);
                            selected.set(c.selected);
                            msg
                        });
                    }
                ) {"Duplicate"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_del.lock();
                        mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                            let msg = do_delete(c);
                            selected.set(c.selected);
                            msg
                        });
                    }
                ) {"Delete"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_focus.lock();
                        mutate_selected(&mut core, inspector, hier_rev, status, do_focus);
                    }
                ) {"Focus"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 3,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_import.lock();
                        if let Some(rel) = import_image(&mut core) {
                            assets.set(core.asset_files.clone());
                            spawn_object(&mut core, "Sprite", Some(&rel));
                            let sel = core.selected;
                            select_object(&mut core, sel, selected, inspector, hier_rev);
                        }
                        status.set(core.status.clone());
                    }
                ) {"Import Image"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 4,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_empty.lock();
                        spawn_object(&mut core, "Empty", None);
                        let sel = core.selected;
                        select_object(&mut core, sel, selected, inspector, hier_rev);
                        status.set(core.status.clone());
                    }
                ) {"Create Empty"}
                control(
                    class = "tool dim", class:hidden = move || menu.get() != 4,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        menu.set(0);
                        let mut core = shared_sprite.lock();
                        let path = core.asset_files.first().cloned();
                        if let Some(path) = path {
                            spawn_object(&mut core, "Sprite", Some(&path));
                            let sel = core.selected;
                            select_object(&mut core, sel, selected, inspector, hier_rev);
                            status.set(core.status.clone());
                        } else {
                            core.status = "Import an image first".into();
                            status.set(core.status.clone());
                        }
                    }
                ) {"Create Sprite"}
                control(class = "tool dim", class:hidden = move || menu.get() != 5, on:click = move |_: &mut EventCx<'_, events::Click>| {
                    layout.set(Layout::default());
                    layout.get_untracked().save();
                    menu.set(0);
                }) {"Reset Layout"}
            }
            row(class = "toolbar", class:live = move || inspector.playing.get()) {
                row(class = "space") {}
                control(
                    class = "tool dim", class:on = move || inspector.playing.get(),
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        toggle_play(&shared_play, selected, inspector, hier_rev, status);
                    }
                ) {{move || if inspector.playing.get() { "Stop" } else { "Play" }}}
                control(class = "tool dim", class:on = move || inspector.paused.get(), on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_pause.lock();
                    if core.playing {
                        core.paused = !core.paused;
                        core.step_once = false;
                        core.status = if core.paused { "Paused" } else { "Playing" }.into();
                    } else { core.status = "Start Play to pause".into(); }
                }) {{move || if inspector.paused.get() { "Resume" } else { "Pause" }}}
                control(class = "tool dim", on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_step.lock();
                    if core.playing {
                        core.paused = true;
                        core.step_once = true;
                        core.status = "Paused  /  advanced one tick".into();
                    } else { core.status = "Start Play to step".into(); }
                }) {"Step"}
                row(class = "space") {}
            }
            row(class = "body") {
              column(class = "workspace") {
               row(class = "body") {
                column(
                    class = "panel",
                    style:width = move || Some(format!("{}px", layout.get().left)),
                    on:pointer_up = move |_: &mut EventCx<'_, events::PointerUp>| {
                        let mut core = shared_panel_drop.lock();
                        if let Some(drag) = core.hier_drag.take() {
                            apply_hier_drop(&mut core, drag, None);
                            hier_rev.set(core.hier_rev);
                            status.set(core.status.clone());
                        }
                    }
                ) {
                    row(class = "axis") {
                        text(class = "label") {"Hierarchy"}
                        control(
                            class = "tool dim",
                            on:click = move |_: &mut EventCx<'_, events::Click>| {
                                let mut core = shared_plus.lock();
                                spawn_object(&mut core, "Empty", None);
                                let sel = core.selected;
                                select_object(&mut core, sel, selected, inspector, hier_rev);
                                status.set(core.status.clone());
                            }
                        ) {"+"}
                    }
                    control(
                        class = "edit",
                        tabindex = Focus::Sequential,
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_search.lock();
                            let buf = core.search.clone();
                            core.edit = Some((EditTarget::Search, buf));
                        }
                    ) {{move || {
                        let q = inspector.search.get();
                        if q.is_empty() { "Search…".into() } else { q }
                    }}}
                    text(class = "hint") {"Drag to reparent · … menu · dblclick rename"}
                    {hierarchy}
                }
                {splitter(layout, Edge::Left)}
                column(class = "viewport") {
                    row(class = "tabs") {
                        control(class = "tab", class:active = move || inspector.view_mode.get() == 0,
                            on:click = move |_: &mut EventCx<'_, events::Click>| { shared_scene.lock().view_mode = ViewMode::Scene; }
                        ) {"Scene"}
                        control(class = "tab", class:active = move || inspector.view_mode.get() == 1,
                            on:click = move |_: &mut EventCx<'_, events::Click>| { shared_game.lock().view_mode = ViewMode::Game; }
                        ) {"Game"}
                    }
                    row(class = "toolbar", class:hidden = move || inspector.view_mode.get() == 1 || inspector.playing.get()) {
                        control(
                    class = "tool dim",
                    class:on = move || inspector.tool.get() == 0,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        shared_tool_m.lock().tool = ToolMode::Move;
                    }
                ) {"Move W"}
                control(
                    class = "tool dim",
                    class:on = move || inspector.tool.get() == 1,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        shared_tool_r.lock().tool = ToolMode::Rotate;
                    }
                ) {"Rotate E"}
                control(
                    class = "tool dim",
                    class:on = move || inspector.tool.get() == 2,
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        shared_tool_s.lock().tool = ToolMode::Scale;
                    }
                ) {"Scale R"}
                control(
                    class = "tool dim",
                    class:on = move || inspector.snap.get(),
                    on:click = move |_: &mut EventCx<'_, events::Click>| {
                        let mut core = shared_snap.lock();
                        core.snap = !core.snap;
                    }
                ) {"Snap"}
                    }
                    {zgui::elements::surface()
                        .class("viewport")
                        .node_ref(surface_ref)
                        .renderer(viewport)
                        .on(events::POINTER_DOWN, on_down)
                        .on(events::POINTER_MOVE, on_move)
                        .on(events::POINTER_UP, on_up)}
                }
               }
               {splitter(layout, Edge::Bottom)}
               column(class = "dock", style:height = move || Some(format!("{}px", layout.get().bottom))) {
                   row(class = "tabs") {
                       control(class = "tab", class:active = move || !layout.get().console,
                           on:click = move |_: &mut EventCx<'_, events::Click>| {
                               let mut value = layout.get_untracked();
                               value.console = false;
                               layout.set(value);
                               value.save();
                           }) {"Project"}
                control(class = "tab", class:active = move || layout.get().console,
                           on:click = move |_: &mut EventCx<'_, events::Click>| {
                               let mut value = layout.get_untracked();
                               value.console = true;
                               layout.set(value);
                               value.save();
                           }) {"Console"}
                   }
                   row(class = "body", class:hidden = move || layout.get().console) {
                       column(class = "folders", style:width = move || Some(format!("{}px", layout.get().left))) {
                           text(class = "label") {"Assets"}
                           text(class = "hint") {"Images"}
                       }
                       column(class = "files") {
                           text(class = "hint") {"Select an image to assign it to the selected object or create a sprite."}
                           {asset_rows}
                       }
                   }
                   column(class = "files", class:hidden = move || !layout.get().console) {
                       {move || inspector.log.get().into_iter().rev().map(|line| view! { text {{line}} }).collect::<Vec<_>>()}
                   }
               }
              }
              {splitter(layout, Edge::Right)}
                column(class = "panel right", style:width = move || Some(format!("{}px", layout.get().right))) {
                    text(class = "label") {"Inspector"}
                    text {{move || {
                        let name = inspector.name.get();
                        if name.is_empty() { "No selection".into() } else { name }
                    }}}
                    column(class:hidden = move || inspector.name.get().is_empty()) {
                    column(class = "field") {
                        text(class = "label") {"Sprite"}
                        text {{move || {
                            let s = inspector.sprite.get();
                            if s.is_empty() { "(none)".into() } else { s }
                        }}}
                        {clear_sprite_btn(shared.clone(), inspector, hier_rev, status)}
                    }
                    column(class = "field") {
                        text(class = "label") {"Parent"}
                        text {{move || inspector.parent.get()}}
                    }
                    column(class = "field") {
                        text(class = "label") {"Transform"}
                        {num_row("Pos X", "pos_x", inspector.pos_x, 8.0, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Pos Y", "pos_y", inspector.pos_y, 8.0, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Pos Z", "pos_z", inspector.pos_z, 0.1, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Rot °", "rot", inspector.rot, 15.0, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Scale X", "scale_x", inspector.scale_x, 0.1, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Scale Y", "scale_y", inspector.scale_y, 0.1, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Size W", "size_w", inspector.size_w, 8.0, shared.clone(), inspector, hier_rev, status)}
                        {num_row("Size H", "size_h", inspector.size_h, 8.0, shared.clone(), inspector, hier_rev, status)}
                        {num_row_u32("Tag", "tag", inspector.tag, 1.0, shared.clone(), inspector, hier_rev, status)}
                    }
                    column(class = "field") {
                        text(class = "label") {"Components"}
                        {component_sections(shared.clone(), inspector, hier_rev, status)}
                        {add_component_menu(shared.clone(), inspector, hier_rev, status)}
                    }
                    }
                }
            }
            control(class = "status", on:click = move |_: &mut EventCx<'_, events::Click>| {
                let mut value = layout.get_untracked();
                value.console = true;
                layout.set(value);
            }) {{move || status.get().chars().take(105).collect::<String>()}}
        }
    }
}

fn row_menu_view(
    shared: Shared,
    id: GameObjectId,
    selected: RwSignal<Option<GameObjectId>>,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) -> impl IntoView {
    let s1 = shared.clone();
    let s2 = shared.clone();
    let s3 = shared.clone();
    let s4 = shared.clone();
    let s5 = shared;
    view! {
        column(class = "menu") {
            control(
                class = "row-item",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = s1.lock();
                    let name = core.object_name(id);
                    core.edit = Some((EditTarget::Rename(id), name));
                    core.row_menu = None;
                    core.bump_hier();
                    hier_rev.set(core.hier_rev);
                }
            ) {"Rename"}
            control(
                class = "row-item",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = s2.lock();
                    core.selected = Some(id);
                    mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                        let msg = do_duplicate(c);
                        selected.set(c.selected);
                        msg
                    });
                    core.row_menu = None;
                }
            ) {"Duplicate"}
            control(
                class = "row-item",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = s3.lock();
                    core.selected = Some(id);
                    mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                        let msg = do_delete(c);
                        selected.set(c.selected);
                        msg
                    });
                    core.row_menu = None;
                }
            ) {"Delete"}
            control(
                class = "row-item",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = s4.lock();
                    core.selected = Some(id);
                    if let Some(child) = spawn_object(&mut core, "Empty", None) {
                        with_session(&mut core, |session, _| {
                            let _ = reparent_object(session.world_mut(), child, Some(id));
                        });
                        capture_edit_snapshot(&mut core);
                        core.bump_hier();
                        select_object(&mut core, Some(child), selected, inspector, hier_rev);
                        core.status = "Created child".into();
                    }
                    core.row_menu = None;
                    status.set(core.status.clone());
                }
            ) {"Create Child"}
            control(
                class = "row-item",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = s5.lock();
                    core.selected = Some(id);
                    mutate_selected(&mut core, inspector, hier_rev, status, do_unparent);
                    core.row_menu = None;
                }
            ) {"Unparent"}
        }
    }
}

fn clear_sprite_btn(
    shared: Shared,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) -> impl IntoView {
    view! {
        control(
            class = "tool dim",
            on:click = move |_: &mut EventCx<'_, events::Click>| {
                let mut core = shared.lock();
                mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                    let Some(id) = c.selected else {
                        return "Nothing selected".into();
                    };
                    with_session(c, |session, _| {
                        if let Some(object) = session.world_mut().get_mut(id) {
                            object.sprite = None;
                        }
                    });
                    "Cleared sprite".into()
                });
            }
        ) {"Clear Sprite"}
    }
}

fn num_row(
    label: &'static str,
    key: &'static str,
    value: RwSignal<f32>,
    step: f32,
    shared: Shared,
    inspector: TransformSignals,
    _hier_rev: RwSignal<u64>,
    _status: RwSignal<String>,
) -> impl IntoView {
    let shared_l = shared.clone();
    let shared_r = shared.clone();
    let shared_edit = shared;
    view! {
        row(class = "axis") {
            text(class = "label property") {{label}}
            control(
                class = "tool dim",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_l.lock();
                    if core.playing { return; }
                    nudge_transform(&mut core, key, -step);
                    capture_edit_snapshot(&mut core);
                    sync_inspector_from_core(&core, inspector);
                }
            ) {"-"}
            control(
                class = "edit",
                tabindex = Focus::Sequential,
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_edit.lock();
                    let v = value.get_untracked();
                    core.edit = Some((EditTarget::Transform(key), format!("{v:.3}")));
                }
            ) {{move || format!("{:.2}", value.get())}}
            control(
                class = "tool dim",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_r.lock();
                    if core.playing { return; }
                    nudge_transform(&mut core, key, step);
                    capture_edit_snapshot(&mut core);
                    sync_inspector_from_core(&core, inspector);
                }
            ) {"+"}
        }
    }
}

fn num_row_u32(
    label: &'static str,
    key: &'static str,
    value: RwSignal<u32>,
    step: f32,
    shared: Shared,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) -> impl IntoView {
    let _ = (hier_rev, status);
    let shared_l = shared.clone();
    let shared_r = shared.clone();
    let shared_edit = shared;
    view! {
        row(class = "axis") {
            text(class = "label property") {{label}}
            control(
                class = "tool dim",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_l.lock();
                    if core.playing { return; }
                    nudge_transform(&mut core, key, -step);
                    capture_edit_snapshot(&mut core);
                    sync_inspector_from_core(&core, inspector);
                }
            ) {"-"}
            control(
                class = "edit",
                tabindex = Focus::Sequential,
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_edit.lock();
                    let v = value.get_untracked();
                    core.edit = Some((EditTarget::Transform(key), v.to_string()));
                }
            ) {{move || value.get().to_string()}}
            control(
                class = "tool dim",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_r.lock();
                    if core.playing { return; }
                    nudge_transform(&mut core, key, step);
                    capture_edit_snapshot(&mut core);
                    sync_inspector_from_core(&core, inspector);
                }
            ) {"+"}
        }
    }
}

fn component_sections(
    shared: Shared,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) -> impl IntoView {
    move || {
        let _ = hier_rev.get();
        let comps = inspector.components.get();
        comps
            .into_iter()
            .map(|name| {
                let shared_rm = shared.clone();
                let shared_fields = shared.clone();
                let name_rm = name.clone();
                let name_fields = name.clone();
                let title = name.clone();
                let fields = {
                    let core = shared_fields.lock();
                    let id = core.selected;
                    id.and_then(|id| core.capture_component(id, &name_fields))
                        .map(|v| fields_from_value(&v))
                        .unwrap_or_default()
                };
                let field_views: Vec<AnyView> = fields
                    .into_iter()
                    .map(|field| {
                        AnyView::new(comp_field_row(
                            shared.clone(),
                            name_fields.clone(),
                            field,
                            inspector,
                            status,
                        ))
                    })
                    .collect();
                view! {
                    column(class = "field") {
                        row(class = "axis") {
                            text {{title.clone()}}
                            control(
                                class = "tool dim",
                                on:click = move |_: &mut EventCx<'_, events::Click>| {
                                    let mut core = shared_rm.lock();
                                    mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                                        let Some(id) = c.selected else {
                                            return "Nothing selected".into();
                                        };
                                        let Some(ty) = c.registry.get(&name_rm).cloned() else {
                                            return "Unknown type".into();
                                        };
                                        with_session(c, |session, _| {
                                            (ty.remove)(session.world_mut(), id);
                                        });
                                        format!("Removed {name_rm}")
                                    });
                                }
                            ) {"Remove"}
                        }
                        {field_views}
                    }
                }
            })
            .collect::<Vec<_>>()
    }
}

fn comp_field_row(
    shared: Shared,
    comp: String,
    field: FieldKind,
    inspector: TransformSignals,
    status: RwSignal<String>,
) -> AnyView {
    match field {
        FieldKind::Number { path, value } => {
            let label = path.last().cloned().unwrap_or_else(|| "value".into());
            let shared_l = shared.clone();
            let shared_r = shared.clone();
            let shared_e = shared;
            let path_l = path.clone();
            let path_r = path.clone();
            let path_e = path;
            let comp_l = comp.clone();
            let comp_r = comp.clone();
            let comp_e = comp;
            AnyView::new(view! {
                row(class = "axis") {
                    text(class = "label") {{label}}
                    control(
                        class = "tool dim",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_l.lock();
                            if let Some(root) = core.selected.and_then(|id| core.capture_component(id, &comp_l)) {
                                if let Ok(v) = set_path(&root, &path_l, json!(value - 0.1)) {
                                    let _ = apply_component_value(&mut core, &comp_l, &v);
                                    capture_edit_snapshot(&mut core);
                                    sync_inspector_from_core(&core, inspector);
                                }
                            }
                        }
                    ) {"-"}
                    control(
                        class = "edit",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_e.lock();
                            core.edit = Some((
                                EditTarget::Component {
                                    name: comp_e.clone(),
                                    path: path_e.clone(),
                                    vec_index: None,
                                },
                                format!("{value}"),
                            ));
                        }
                    ) {{format!("{value:.3}")}}
                    control(
                        class = "tool dim",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_r.lock();
                            if let Some(root) = core.selected.and_then(|id| core.capture_component(id, &comp_r)) {
                                if let Ok(v) = set_path(&root, &path_r, json!(value + 0.1)) {
                                    let _ = apply_component_value(&mut core, &comp_r, &v);
                                    capture_edit_snapshot(&mut core);
                                    sync_inspector_from_core(&core, inspector);
                                }
                            }
                        }
                    ) {"+"}
                }
            })
        }
        FieldKind::Bool { path, value } => {
            let label = path.last().cloned().unwrap_or_else(|| "flag".into());
            AnyView::new(view! {
                row(class = "axis") {
                    text(class = "label") {{label}}
                    control(
                        class = "tool dim",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared.lock();
                            if let Some(root) = core.selected.and_then(|id| core.capture_component(id, &comp)) {
                                if let Ok(v) = set_path(&root, &path, Value::Bool(!value)) {
                                    let _ = apply_component_value(&mut core, &comp, &v);
                                    capture_edit_snapshot(&mut core);
                                    sync_inspector_from_core(&core, inspector);
                                    status.set(core.status.clone());
                                }
                            }
                        }
                    ) {{if value { "true" } else { "false" }}}
                }
            })
        }
        FieldKind::String { path, value } => {
            let label = path.last().cloned().unwrap_or_else(|| "text".into());
            let shown = value.clone();
            AnyView::new(view! {
                row(class = "axis") {
                    text(class = "label") {{label}}
                    control(
                        class = "edit",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared.lock();
                            core.edit = Some((
                                EditTarget::Component {
                                    name: comp.clone(),
                                    path: path.clone(),
                                    vec_index: None,
                                },
                                value.clone(),
                            ));
                        }
                    ) {{shown}}
                }
            })
        }
        FieldKind::VecNumber {
            path, index, value, ..
        } => {
            let axis = ["X", "Y", "Z"].get(index).copied().unwrap_or("?");
            let shared_l = shared.clone();
            let shared_r = shared.clone();
            let shared_e = shared;
            let path_l = path.clone();
            let path_r = path.clone();
            let path_e = path;
            let comp_l = comp.clone();
            let comp_r = comp.clone();
            let comp_e = comp;
            AnyView::new(view! {
                row(class = "axis") {
                    text(class = "label") {{axis}}
                    control(
                        class = "tool dim",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_l.lock();
                            if let Some(root) = core.selected.and_then(|id| core.capture_component(id, &comp_l)) {
                                if let Ok(v) = set_vec_axis(&root, &path_l, index, value - 0.1) {
                                    let _ = apply_component_value(&mut core, &comp_l, &v);
                                    capture_edit_snapshot(&mut core);
                                    sync_inspector_from_core(&core, inspector);
                                }
                            }
                        }
                    ) {"-"}
                    control(
                        class = "edit",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_e.lock();
                            core.edit = Some((
                                EditTarget::Component {
                                    name: comp_e.clone(),
                                    path: path_e.clone(),
                                    vec_index: Some(index),
                                },
                                format!("{value}"),
                            ));
                        }
                    ) {{format!("{value:.3}")}}
                    control(
                        class = "tool dim",
                        on:click = move |_: &mut EventCx<'_, events::Click>| {
                            let mut core = shared_r.lock();
                            if let Some(root) = core.selected.and_then(|id| core.capture_component(id, &comp_r)) {
                                if let Ok(v) = set_vec_axis(&root, &path_r, index, value + 0.1) {
                                    let _ = apply_component_value(&mut core, &comp_r, &v);
                                    capture_edit_snapshot(&mut core);
                                    sync_inspector_from_core(&core, inspector);
                                }
                            }
                        }
                    ) {"+"}
                }
            })
        }
    }
}

fn add_component_menu(
    shared: Shared,
    inspector: TransformSignals,
    hier_rev: RwSignal<u64>,
    status: RwSignal<String>,
) -> impl IntoView {
    let shared_toggle = shared.clone();
    let shared_list = shared;
    view! {
        column {
            control(
                class = "tool dim",
                on:click = move |_: &mut EventCx<'_, events::Click>| {
                    let mut core = shared_toggle.lock();
                    core.add_menu_open = !core.add_menu_open;
                }
            ) {"Add Component"}
            {move || {
                let open = inspector.add_open.get();
                if !open {
                    return Vec::<AnyView>::new();
                }
                let names = {
                    let core = shared_list.lock();
                    let on = core
                        .selected
                        .map(|id| core.component_names_on(id))
                        .unwrap_or_default();
                    core.registry
                        .type_names()
                        .into_iter()
                        .filter(|n| !on.contains(n))
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                };
                names
                    .into_iter()
                    .map(|name| {
                        let shared = shared_list.clone();
                        let name_c = name.clone();
                        AnyView::new(view! {
                            control(
                                class = "row-item",
                                on:click = move |_: &mut EventCx<'_, events::Click>| {
                                    let mut core = shared.lock();
                                    mutate_selected(&mut core, inspector, hier_rev, status, |c| {
                                        let Some(id) = c.selected else {
                                            return "Nothing selected".into();
                                        };
                                        let Some(ty) = c.registry.get(&name_c).cloned() else {
                                            return "Unknown type".into();
                                        };
                                        let value = (ty.default_value)();
                                        let mut err = None;
                                        with_session(c, |session, _| {
                                            if let Err(e) = (ty.apply)(session.world_mut(), id, &value) {
                                                err = Some(e);
                                            }
                                        });
                                        c.add_menu_open = false;
                                        err.unwrap_or_else(|| format!("Added {name_c}"))
                                    });
                                }
                            ) {{name}}
                        })
                    })
                    .collect::<Vec<_>>()
            }}
        }
    }
}

fn main() -> Result<(), zgui::Error> {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("project");
    let _ = std::env::set_current_dir(&project);

    app()
        .with_title("Beton Editor  —  Main")
        .with_size(1280.0, 720.0)
        .with_stylesheet(STYLE)
        .run(|| view! { EditorApp() })
}
