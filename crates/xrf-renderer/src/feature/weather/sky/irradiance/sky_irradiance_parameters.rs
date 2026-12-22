use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, StorageValueMut, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::weather::sky::irradiance::sky_level_uniform::SkyLevelUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// What projecting the sky's irradiance reads and writes: both keyframes' sky cubes, irradiance cubes and clouds and
/// their samplers, the lighting that blends and tints them, what brings it to the light's level, the exposure whose
/// scale the sky is drawn on, and the lighting so levelled, which holds the last frame's till then.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct SkyIrradianceParameters<'a> {
  #[texture(cube, float)]
  pub sky_cube_0: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_1: GraphTexture,
  #[texture(cube, float)]
  pub sky_environment_0: GraphTexture,
  #[texture(cube, float)]
  pub sky_environment_1: GraphTexture,
  #[texture(d2, float)]
  pub sky_clouds_0: GraphTexture,
  #[texture(d2, float)]
  pub sky_clouds_1: GraphTexture,
  #[sampler(filtering)]
  pub sky_clamp: &'a wgpu::Sampler,
  #[sampler(filtering)]
  pub sky_repeat: &'a wgpu::Sampler,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub sky_level: UniformBinding<SkyLevelUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[storage]
  pub levelled: StorageValueMut<LightingUniform>,
}
