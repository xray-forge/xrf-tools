use tauri::State;
use xrf_renderer_contract::RenderViewportId;

use crate::viewport::RenderViewports;

/// Stops drawing a viewport; the GPU stops a few seconds after the last viewport and retain are gone.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "detach_viewport")]
pub(crate) fn render_detach_viewport(viewports: State<'_, RenderViewports>, viewport: RenderViewportId) {
  viewports.detach(viewport);
}
