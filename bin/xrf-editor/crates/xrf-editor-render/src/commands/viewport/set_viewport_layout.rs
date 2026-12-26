use tauri::State;
use xrf_renderer_contract::{RenderViewportId, RenderViewportLayout};

use crate::renderer::Renderer;

/// Moves a viewport to its element's current place and sets what the page shows around it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_viewport_layout")]
pub(crate) fn render_set_viewport_layout(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  layout: RenderViewportLayout,
) {
  renderer.set_viewport_layout(viewport, layout);
}
