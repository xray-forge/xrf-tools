use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;

/// Parameters of FSR's reactive mask: the frame before and after the water and blended surfaces.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct FsrReactiveParameters {
  #[uniform]
  pub fsr: UniformBinding<FsrUniform>,
  #[texture(d2, unfilterable)]
  pub opaque: GraphTexture,
  #[texture(d2, unfilterable)]
  pub color: GraphTexture,
}
