use tauri::State;
use xrf_renderer_contract::RenderSettings;

use crate::renderer::Renderer;

/// Applies settings to every native viewport.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "configure")]
pub(crate) fn render_configure(renderer: State<'_, Renderer>, settings: RenderSettings) {
  renderer.configure(settings);
}
