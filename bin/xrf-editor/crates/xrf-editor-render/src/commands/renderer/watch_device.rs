use tauri::State;
use tauri::ipc::Channel;
use xrf_editor_core::window::InvokingWindow;
use xrf_renderer_contract::RenderDeviceReport;

use crate::device::RenderDeviceWatchers;
use crate::renderer::Renderer;

/// Reports the GPU every viewport is drawn on and its capabilities, now and on every change; null while no GPU runs.
///
/// It replaces the earlier watch of the calling window's page, and ends when the page reloads or the window closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "watch_device")]
pub(crate) fn render_watch_device(
  watchers: State<'_, RenderDeviceWatchers>,
  renderer: State<'_, Renderer>,
  window: InvokingWindow,
  device: Channel<Option<RenderDeviceReport>>,
) {
  watchers.watch(window.get_label(), device, &renderer);
}
