use tauri::State;
use xrf_renderer_contract::{RenderSelection, RenderViewportId};

use crate::renderer::Renderer;

/// Marks the selected part of a viewport's level, or clears the selection.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_selection")]
pub(crate) fn render_set_selection(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  selection: Option<RenderSelection>,
) {
  renderer.set_selection(viewport, selection);
}
