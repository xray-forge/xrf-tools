use xrf_renderer_core::GraphTexture;

/// The rain shadow map's depth and pyramid as the graph knows them.
#[derive(Clone, Copy)]
pub(crate) struct RainShadowTextures {
  pub depth: GraphTexture,
  pub pyramid: GraphTexture,
}
