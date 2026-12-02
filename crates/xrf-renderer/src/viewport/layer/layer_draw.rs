use std::ops::Range;

use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;
use crate::contract::viewport::render_rect::RenderRect;

/// Uploaded layer mesh: clip, texture, and index and vertex ranges in the layer buffers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayerDraw {
  pub clip: RenderRect,
  pub texture: RenderLayerTextureId,
  pub indices: Range<u32>,
  pub base_vertex: i32,
}
