use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::pass::toroidal_scroll::toroidal_scroll_uniform::ToroidalScrollUniform;

/// What shifting a top-down map reads: its copy as it stood, and how far it moved.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct ToroidalScrollParameters {
  #[texture(d2, depth)]
  pub previous: GraphTexture,
  #[uniform]
  pub shift: UniformBinding<ToroidalScrollUniform>,
}
