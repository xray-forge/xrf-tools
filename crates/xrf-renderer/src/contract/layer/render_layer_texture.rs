use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;

/// Pixels for a layer texture: a whole new texture, or a region of an existing one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderLayerTexture {
  pub id: RenderLayerTextureId,
  /// Region origin from the top left; `None` creates a whole new texture of the pixels' size.
  pub origin: Option<[u32; 2]>,
  pub width: u32,
  pub height: u32,
  /// Eight-bit premultiplied display-encoded RGBA, row by row.
  pub pixels: Vec<u8>,
  /// Whether it is sampled nearest instead of linear.
  pub is_nearest: bool,
}
