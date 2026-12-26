use xrf_editor_core::TauriResult;

use crate::diagnostics::HostInfo;

/// Returns the machine and runtime versions the application runs on.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_host_info")]
pub(crate) async fn system_get_host_info() -> TauriResult<HostInfo> {
  // Off the async workers, because it waits for the system and the webview.
  tauri::async_runtime::spawn_blocking(HostInfo::read)
    .await
    .map_err(|error| format!("The host could not be read: {error}"))
}
