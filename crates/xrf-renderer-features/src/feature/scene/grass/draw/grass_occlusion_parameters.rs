use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;

/// Occlusion test of the grass's cull: this frame's static depth pyramid and the view it was reduced through.
/// `has_history` is 0 where the pyramid has no depth of this frame.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct GrassOcclusionParameters {
  #[texture(d2, unfilterable)]
  pub pyramid: GraphTexture,
  #[uniform]
  pub occlusion: UniformBinding<StaticOcclusionUniform>,
}
