use tauri::State;
use xrf_renderer_contract::{RenderSelection, RenderViewportId};

use crate::renderer::Renderer;

/// Mark what of one viewport's level is selected, or nothing.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_selection")]
pub(crate) fn render_set_selection(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  selection: Option<RenderSelection>,
) {
  renderer.set_selection(viewport, selection);
}
