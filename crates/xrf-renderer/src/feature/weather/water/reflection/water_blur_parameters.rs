use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::water::reflection::water_blur_uniform::WaterBlurUniform;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;

/// What one way of the refractive water's reflection blur reads: its source, the refractive water's uniform, and its
/// way.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(crate) struct WaterBlurParameters<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[sampler(filtering)]
  pub source_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub refractive: UniformBinding<RefractiveWaterUniform>,
  #[uniform]
  pub blur: UniformBinding<WaterBlurUniform>,
}
