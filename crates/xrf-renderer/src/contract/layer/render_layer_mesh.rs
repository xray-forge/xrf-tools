use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;
use crate::contract::layer::render_layer_vertex::RenderLayerVertex;
use crate::contract::viewport::render_rect::RenderRect;

/// Layer triangles clipped to a window rectangle and sampling one texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLayerMesh {
  /// Clip rectangle in device pixels.
  pub clip: RenderRect,
  pub texture: RenderLayerTextureId,
  pub vertices: Vec<RenderLayerVertex>,
  /// Three indices into `vertices` per triangle.
  pub indices: Vec<u32>,
}
