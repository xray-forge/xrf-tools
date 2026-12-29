use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::sky::prefilter::sky_prefilter_uniform::SkyPrefilterUniform;

/// Bindings of filling one mip of the prefiltered sky cube.
///
/// It reads both keyframes' sky cubes and clouds with their samplers, the mips before it (an empty texture for the
/// first), the lighting that blends and tints the sky, the exposure and the settings of the mip, and writes the six
/// faces.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct SkyPrefilterParameters<'a> {
  #[texture(cube, float)]
  pub sky_cube_0: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_1: GraphTexture,
  #[texture(d2, float)]
  pub sky_clouds_0: GraphTexture,
  #[texture(d2, float)]
  pub sky_clouds_1: GraphTexture,
  #[sampler(filtering)]
  pub sky_clamp: &'a wgpu::Sampler,
  #[sampler(filtering)]
  pub sky_repeat: &'a wgpu::Sampler,
  #[texture(cube, float)]
  pub source: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[uniform]
  pub settings: UniformBinding<SkyPrefilterUniform>,
  #[storage_texture(d2_array, rgba16float, write)]
  pub faces: GraphTexture,
}
