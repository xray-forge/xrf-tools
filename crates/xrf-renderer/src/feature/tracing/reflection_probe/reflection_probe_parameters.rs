use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::tracing::reflection_probe::reflection_probe_uniform::ReflectionProbeUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// What resolving one face of the reflection probe reads and writes: the faces' G-buffer arrays, read at the face's
/// layer, both keyframes' skies, the lighting and exposure, and the cube's first mip, whose face it writes.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ReflectionProbeParameters<'a> {
  #[texture(d2_array, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2_array, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2_array, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2_array, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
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
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[uniform]
  pub settings: UniformBinding<ReflectionProbeUniform>,
  #[storage_texture(d2_array, rgba16float, write)]
  pub faces: GraphTexture,
}
