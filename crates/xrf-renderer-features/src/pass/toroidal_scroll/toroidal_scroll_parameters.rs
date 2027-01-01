use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::pass::toroidal_scroll::toroidal_scroll_uniform::ToroidalScrollUniform;

/// Bindings of the pass that shifts a top-down map: the copy of its old depth, and the shift.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct ToroidalScrollParameters {
  #[texture(d2, depth)]
  pub previous: GraphTexture,
  #[uniform]
  pub shift: UniformBinding<ToroidalScrollUniform>,
}
