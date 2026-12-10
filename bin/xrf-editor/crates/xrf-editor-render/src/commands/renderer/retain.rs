use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::window::InvokingWindow;
use xrf_renderer_contract::RenderRetainId;

use crate::viewport::RenderViewports;

/// Start the renderer's GPU and keep it for the calling window's page, so a tool whose viewports come and go draws at
/// once. Retained until released, the page reloads or the window closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "retain")]
pub(crate) fn render_retain(
  viewports: State<'_, RenderViewports>,
  window: InvokingWindow,
) -> TauriResult<RenderRetainId> {
  viewports.retain(window.get_label())
}
