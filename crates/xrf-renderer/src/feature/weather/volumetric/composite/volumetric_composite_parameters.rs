use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the volumetric composite: the depth, the lighting and the exposure, the integrated froxels, and the frame
/// before them for `VolumetricCompositeDraw::Over`, bound as a single empty texel for the other draw.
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
