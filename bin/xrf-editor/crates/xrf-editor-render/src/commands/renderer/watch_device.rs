use tauri::State;
use tauri::ipc::Channel;
use xrf_editor_core::window::InvokingWindow;
use xrf_renderer_contract::RenderDeviceReport;

use crate::device::RenderDeviceWatchers;
use crate::renderer::Renderer;

/// Be told the GPU the renderer draws every viewport on and what it can do, now and as that changes, or none while no
/// GPU is started; replaces the calling window's page's earlier watch, and ends as the page reloads or the window
/// closes.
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
