use xrf_renderer_core::{PassParameters, UniformBinding};

use crate::feature::scene::statics::cull::shadow_cull_uniform::ShadowCullUniform;

/// What a cull of several shadow views in one dispatch reads besides the scene: each view's frustum, ranges and flags.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct ShadowCullParameters {
  #[uniform]
  pub shadow_views: UniformBinding<ShadowCullUniform>,
}
