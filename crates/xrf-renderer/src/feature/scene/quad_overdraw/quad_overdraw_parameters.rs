use xrf_renderer_core::{GraphTexture, PassParameters};

/// What the quad overdraw's count reads: the triangle each pixel of the static scene's G-buffer shades.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct QuadOverdrawParameters {
  #[texture(d2, uint)]
  pub triangle_ids: GraphTexture,
}
