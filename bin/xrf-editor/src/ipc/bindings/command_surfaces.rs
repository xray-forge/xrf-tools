//! Tauri plugins whose commands are mirrored into the frontend.

use xrf_ipc_typescript::IpcCommandSurface;

/// Returns the command surfaces of every plugin crate, sorted by plugin name, the order their modules are written in.
///
/// The registry's tests check that no plugin is missing.
pub(crate) fn command_surfaces<R: tauri::Runtime>() -> Vec<IpcCommandSurface<R>> {
  macro_rules! collect_surfaces {
    ($($krate:ident),*) => {
      [$($krate::ipc::list_surfaces::<R>(),)*].into_iter().flatten().collect::<Vec<IpcCommandSurface<R>>>()
    };
  }

  let mut surfaces: Vec<IpcCommandSurface<R>> = for_each_plugin_crate!(collect_surfaces);

  surfaces.sort_by_key(|surface| surface.name);

  surfaces
}
