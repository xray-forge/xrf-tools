use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::upscale::upscale_uniform::UpscaleUniform;

/// Parameters of an upscale stage: the scene for EASU or the upscaled frame for RCAS, and the uniform.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(crate) struct UpscaleParameters {
  #[texture(d2, unfilterable)]
  pub source: GraphTexture,
  #[uniform]
  pub upscale: UniformBinding<UpscaleUniform>,
}
