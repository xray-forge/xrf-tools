use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings of the quad overdraw count: the triangle id of each G-buffer pixel.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct QuadOverdrawParameters {
  #[texture(d2, uint)]
  pub triangle_ids: GraphTexture,
}
