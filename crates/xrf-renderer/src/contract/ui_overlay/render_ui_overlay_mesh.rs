use crate::contract::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;
use crate::contract::ui_overlay::render_ui_overlay_vertex::RenderUiOverlayVertex;
use crate::contract::viewport::render_rect::RenderRect;

/// Layer triangles clipped to a window rectangle and sampling one texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderUiOverlayMesh {
  /// Clip rectangle in device pixels.
  pub clip: RenderRect,
  pub texture: RenderUiOverlayTextureId,
  pub vertices: Vec<RenderUiOverlayVertex>,
  /// Three indices into `vertices` per triangle.
  pub indices: Vec<u32>,
}
