use tauri::State;
use xrf_build_info::BuildInfo;

/// Returns the version and build details of the running application.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_build_info")]
pub(crate) fn system_get_build_info(build: State<'_, BuildInfo>) -> BuildInfo {
  build.inner().clone()
}
