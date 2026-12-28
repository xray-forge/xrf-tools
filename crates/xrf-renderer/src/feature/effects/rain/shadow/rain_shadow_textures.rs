use xrf_renderer_core::GraphTexture;

/// Graph handles of the rain shadow map's depth and pyramid, and whether this frame draws them.
#[derive(Clone, Copy)]
pub(crate) struct RainShadowTextures {
  pub depth: GraphTexture,
  pub pyramid: GraphTexture,
  pub is_due: bool,
}
