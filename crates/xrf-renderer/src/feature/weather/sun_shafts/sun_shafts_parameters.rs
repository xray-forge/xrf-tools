use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the sun's shafts: the depth, the sun's cascades, the lighting and the exposure, and for the composite the
/// images it adds.
///
/// Those are the half-size march, the local lights' shafts, or the integrated froxels in place of both, and the frame
/// before the shafts for `SunShaftsDraw::Over`. An image that is not drawn or not read is bound as a single empty
/// texel.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SunShaftsParameters<'a> {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[include]
  pub sun_maps: SunShadowMapParameters,
  #[uniform]
  pub shadows: UniformBinding<ShadowUniform>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d2, unfilterable)]
  pub shafts: GraphTexture,
  #[texture(d2, unfilterable)]
  pub volumetric_lights: GraphTexture,
  #[texture(d2, unfilterable)]
  pub scene_before: GraphTexture,
  #[uniform]
  pub froxels: UniformBinding<FroxelUniform>,
  #[texture(d3, float)]
  pub froxel_integrated: GraphTexture,
  #[sampler(filtering)]
  pub froxel_sampler: &'a wgpu::Sampler,
}
