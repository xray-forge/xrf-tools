use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::volumetric_light_record::VolumetricLightRecord;
use crate::feature::lighting::lights::records::volumetric_lights_uniform::VolumetricLightsUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the volumetric light pass.
///
/// The shafts to draw, the records of their lights, the shadow atlas with its comparison sampler, the noise, the
/// frame's depth and the lighting. At the authored levels the shafts gather display values.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct VolumetricLightParameters<'a> {
  #[storage]
  pub volumetric_lights: StorageArray<VolumetricLightRecord>,
  #[storage]
  pub records: StorageArray<LightRecord>,
  #[texture(d2, depth)]
  pub shadow_atlas: GraphTexture,
  #[sampler(comparison)]
  pub shadow_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub volumes: UniformBinding<VolumetricLightsUniform>,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
