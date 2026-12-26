use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::window::InvokingWindow;
use xrf_renderer_contract::RenderRetainId;

use crate::viewport::RenderViewports;

/// Starts the renderer's GPU and keeps it running for the calling window's page, so later viewports draw at once.
///
/// The retain lasts until it is released, the page reloads or the window closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "retain")]
pub(crate) fn render_retain(
  viewports: State<'_, RenderViewports>,
  window: InvokingWindow,
) -> TauriResult<RenderRetainId> {
  viewports.retain(window.get_label())
}
