use tauri::State;
use xrf_renderer_contract::{RenderOverlay, RenderViewportId};

use crate::renderer::Renderer;

/// Set the helpers drawn over one viewport's frame: at once, or from the first frame showing `scene` (as a load report
/// numbers it), so helpers sized to a model never stand over the one it replaces.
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
