//! Hot-reloadable game plugin ABI for the desktop editor.
//!
//! Games call [`export_plugin!`] to expose `register` + `update`. The editor
//! loads the resulting dynamic library, checks [`BETON_ABI`], and calls into
//! the vtable. Component stores from a plugin must be dropped via
//! [`crate::World::drop_all_components`] before the library is unloaded.

use crate::core::object::ComponentRegistry;

/// ABI string baked at compile time (rustc + target + profile + beton version).
///
/// The editor refuses to load a plugin whose [`PluginVTable::abi`] differs.
pub const BETON_ABI: &str = env!("BETON_ABI");

/// Entry table exported by a game `cdylib`.
#[repr(C)]
pub struct PluginVTable {
    /// Must equal the host's [`BETON_ABI`].
    pub abi: &'static str,
    /// Register serde / marker components into the host registry.
    pub register: fn(&mut ComponentRegistry),
    /// One Play-mode frame. `ctx` is a `*mut Context` cast to `*mut ()`.
    ///
    /// Returns `false` if the call panicked (caught inside the plugin).
    pub update_raw: fn(*mut ()) -> bool,
}

/// Symbol name the editor looks up with `libloading`.
pub const PLUGIN_ENTRY: &[u8] = b"beton_plugin_v1\0";

/// Export a game plugin entry point for the editor hot-reload loader.
///
/// ```ignore
/// fn register(r: &mut beton::ComponentRegistry) { /* ... */ }
/// fn update(ctx: &mut beton::Context<'_>) { /* ... */ }
/// beton::export_plugin!(register, update);
/// ```
#[macro_export]
macro_rules! export_plugin {
    ($register:expr, $update:expr) => {
        /// C ABI entry used by the beton editor.
        #[no_mangle]
        pub extern "C" fn beton_plugin_v1() -> *const $crate::PluginVTable {
            fn register_wrap(reg: &mut $crate::ComponentRegistry) {
                let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ($register)(reg);
                }));
            }

            fn update_raw(ptr: *mut ()) -> bool {
                if ptr.is_null() {
                    return false;
                }
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    // SAFETY: host passes a live `Context` for the duration of this call.
                    let ctx = unsafe { &mut *(ptr as *mut $crate::Context<'_>) };
                    ($update)(ctx);
                }));
                result.is_ok()
            }

            static VTABLE: $crate::PluginVTable = $crate::PluginVTable {
                abi: $crate::BETON_ABI,
                register: register_wrap,
                update_raw,
            };
            &VTABLE
        }
    };
}
