use xrf_editor_core::TauriResult;
use xrf_renderer_contract::RenderBackendAvailability;

/// Say which graphics backends the renderer can draw with on this machine, and on which GPU, for the settings to offer
/// only those; each is probed off the render thread.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_backends")]
pub(crate) async fn render_list_backends() -> TauriResult<Vec<RenderBackendAvailability>> {
  tauri::async_runtime::spawn_blocking(xrf_renderer::probe_render_backends)
    .await
    .map_err(|error| format!("Probing the graphics backends failed: {error}"))
}
