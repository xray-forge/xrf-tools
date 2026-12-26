use xrf_renderer_core::{GraphTexture, PassParameters};

/// Texture of one flare, or of the gradient.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct FlareTextureParameters {
  #[texture(d2, float)]
  pub flare_texture: GraphTexture,
}
