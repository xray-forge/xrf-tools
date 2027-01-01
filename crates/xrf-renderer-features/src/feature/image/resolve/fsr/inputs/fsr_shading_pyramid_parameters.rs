use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;

/// Parameters of the shading change pyramid's first level: the dilated motion, and the luma of this frame and the last.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct FsrShadingPyramidParameters {
  #[uniform]
  pub fsr: UniformBinding<FsrUniform>,
  #[texture(d2, unfilterable)]
  pub dilated_motion: GraphTexture,
  #[texture(d2, unfilterable)]
  pub luma: GraphTexture,
  #[texture(d2, unfilterable)]
  pub previous_luma: GraphTexture,
}
