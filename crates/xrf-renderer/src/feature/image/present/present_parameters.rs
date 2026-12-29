use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Parameters of the present pass: the finished scene, its bloom, the marked models, and the targets and lighting shown
/// by debug views.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(crate) struct PresentParameters<'a> {
  #[texture(d2, unfilterable)]
  pub scene: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub occlusion_target: GraphTexture,
  #[uniform]
  pub present: UniformBinding<PresentUniform>,
  /// Upscaled frame, or the scene again when there is none.
  #[texture(d2, float)]
  pub upscaled: GraphTexture,
  #[texture(d2, unfilterable)]
  pub motion_target: GraphTexture,
  #[texture(d2, float)]
  pub bloom_target: GraphTexture,
  #[sampler(filtering)]
  pub bloom_sampler: &'a wgpu::Sampler,
  #[texture(d2, unfilterable)]
  pub indirect_light: GraphTexture,
  #[texture(d2, unfilterable)]
  pub reflections: GraphTexture,
  #[texture(d2, unfilterable)]
  pub reflection_ends: GraphTexture,
  /// Marked models at the drawn size, or an empty texel when none is marked (`ViewTargets::MARKS`).
  #[texture(d2, unfilterable)]
  pub mark_target: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
