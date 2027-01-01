use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;

/// Inputs of the volumetric composite: the depth, the lighting and the exposure, the frame before the composite, and the
/// integrated froxels.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct VolumetricCompositeParameters<'a> {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d2, unfilterable)]
  pub scene_before: GraphTexture,
  #[uniform]
  pub froxels: UniformBinding<FroxelUniform>,
  #[texture(d3, float)]
  pub froxel_integrated: GraphTexture,
  #[sampler(filtering)]
  pub froxel_sampler: &'a wgpu::Sampler,
}
