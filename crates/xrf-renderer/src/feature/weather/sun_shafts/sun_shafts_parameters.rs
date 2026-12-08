use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// What the sun's shafts read: the depth, the sun's shadow cascades, the frame's lighting and exposure, the half-size
/// march the composite brings up, nothing while it is marched or where the sun's shafts are not drawn, and the local
/// lights' shafts the composite adds with them, nothing where none draws any; or the froxel volume's froxels in place
/// of both, integrated along the view, a volume of one where none is drawn; and the frame as it stood before them, which
/// the authored levels' composite writes over from (`SunShaftsDraw::Over`), nothing elsewhere.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SunShaftsParameters<'a> {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2_array, depth)]
  pub shadow_maps: GraphTexture,
  #[texture(d2_array, depth)]
  pub far_shadow_maps: GraphTexture,
  #[texture(d2_array, depth)]
  pub frame_shadow_maps: GraphTexture,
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
