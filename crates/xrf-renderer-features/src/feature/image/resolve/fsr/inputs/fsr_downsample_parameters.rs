use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;

/// Parameters of an FSR downsample: the level to halve.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct FsrDownsampleParameters {
  #[uniform]
  pub fsr: UniformBinding<FsrUniform>,
  #[texture(d2, unfilterable)]
  pub source: GraphTexture,
}
