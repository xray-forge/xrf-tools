use xrf_renderer_core::{PassParameters, UniformBinding};

use crate::feature::scene::statics::cull::cascade_cull_uniform::CascadeCullUniform;

/// What a cull of every sun cascade's cut in one dispatch reads besides the scene: each cut's frustum and ranges.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct CascadeCullParameters {
  #[uniform]
  pub cascades: UniformBinding<CascadeCullUniform>,
}
