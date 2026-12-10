use tauri::State;
use xrf_renderer_contract::RenderSettings;

use crate::renderer::Renderer;

/// Apply settings every native viewport draws with.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "configure")]
pub(crate) fn render_configure(renderer: State<'_, Renderer>, settings: RenderSettings) {
  renderer.configure(settings);
}
