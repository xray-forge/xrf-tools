use xrf_renderer_core::GraphTexture;

/// Graph handles of the rain shadow map's depth and pyramid.
#[derive(Clone, Copy)]
pub(crate) struct RainShadowTextures {
  pub depth: GraphTexture,
  pub pyramid: GraphTexture,
}
