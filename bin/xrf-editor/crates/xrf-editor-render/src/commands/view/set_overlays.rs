use tauri::State;
use xrf_renderer_contract::{RenderOverlay, RenderViewportId};

use crate::renderer::Renderer;

/// Sets the helpers drawn over a viewport's frame, at once or from the first frame that shows `scene`.
///
/// `scene` is a scene number from a load report; it keeps helpers sized for a new model off the model before it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_overlays")]
pub(crate) fn render_set_overlays(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  overlays: Vec<RenderOverlay>,
  scene: Option<u32>,
) {
  renderer.set_overlays(viewport, overlays, scene);
}
