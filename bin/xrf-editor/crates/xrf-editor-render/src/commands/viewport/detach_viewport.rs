use tauri::State;
use xrf_renderer_contract::RenderViewportId;

use crate::viewport::RenderViewports;

/// Stop drawing a viewport; the GPU goes a few seconds after the last one.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "detach_viewport")]
pub(crate) fn render_detach_viewport(viewports: State<'_, RenderViewports>, viewport: RenderViewportId) {
  viewports.detach(viewport);
}
