use tauri::State;
use xrf_editor_core::window::InvokingWindow;
use xrf_renderer_contract::RenderRetainId;

use crate::viewport::RenderViewports;

/// Releases a retain taken by the calling window's page; another window's retain is left alone.
///
/// The GPU stops a few seconds after the last retain and viewport are gone.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "release_retain")]
pub(crate) fn render_release_retain(
  window: InvokingWindow,
  viewports: State<'_, RenderViewports>,
  retain: RenderRetainId,
) {
  viewports.release_retain(window.get_label(), retain);
}
