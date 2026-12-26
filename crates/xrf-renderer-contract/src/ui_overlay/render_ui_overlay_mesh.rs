use crate::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;
use crate::ui_overlay::render_ui_overlay_vertex::RenderUiOverlayVertex;
use crate::viewport::render_rect::RenderRect;

/// Triangles clipped to a window rectangle that sample one texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderUiOverlayMesh {
  /// Clip rectangle in device pixels.
  pub clip: RenderRect,
  pub texture: RenderUiOverlayTextureId,
  pub vertices: Vec<RenderUiOverlayVertex>,
  /// Three indices into `vertices` for each triangle.
  pub indices: Vec<u32>,
}
