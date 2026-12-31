use xrf_renderer_core::GraphTexture;

/// Textures the cascades draw into: the maps the sun samples, and the static layers when they exist.
#[derive(Clone, Copy)]
pub(super) struct CascadeTextures {
  pub maps: GraphTexture,
  pub statics: Option<GraphTexture>,
}
