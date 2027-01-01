use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the combine: the G-buffer, its light and split specular, the material table, the frame's lighting and
/// exposure, and the results of the earlier passes.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct CombineParameters<'a> {
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_target: GraphTexture,
  /// Coloured specular of the sun and the lamps under the shared BRDF; an empty texel elsewhere.
  #[texture(d2, unfilterable)]
  pub specular_target: GraphTexture,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d2, unfilterable)]
  pub occlusion_target: GraphTexture,
  /// Sky the distance fog fades into, at half the frame's size.
  #[texture(d2, float)]
  pub sky_behind_map: GraphTexture,
  /// The sky's haze, which the far ground fades into under the horizon through the height fog.
  #[texture(d2, float)]
  pub haze_map: GraphTexture,
  #[texture(d2, unfilterable)]
  pub indirect_light: GraphTexture,
  #[texture(d2, unfilterable)]
  pub reflections: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_surface: GraphTexture,
  /// Gloss the reflections' wet reach added beyond the engine's own wetting, which the lights' specular leaves out.
  #[texture(d2, unfilterable)]
  pub wet_reach: GraphTexture,
  /// Share of the sun reaching each pixel, which shadows the sun's glint on a wet surface's water film.
  #[texture(d2, unfilterable)]
  pub sun_seen: GraphTexture,
}
