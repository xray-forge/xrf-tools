use crate::contract::layer::render_layer_texture::RenderLayerTexture;
use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;

/// Layer texture changes in order: pixel writes, then frees. Unlike a layer, each is applied in order rather than
/// replaced, since a glyph atlas grows by building on earlier regions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderLayerTextures {
  pub set: Vec<RenderLayerTexture>,
  pub free: Vec<RenderLayerTextureId>,
}
