use xrf_renderer_core::{GraphTexture, PassParameters, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::tracing::reflections::reflection_uniform::ReflectionUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the screen-space reflections' stages:
///
/// - The G-buffer with its light, specular, occlusion and motion, the wet surface, the material table, the lighting, the
///   exposure and the settings.
/// - The nearest depth pyramid, and the blue noise that scatters the rays.
/// - The last frame's scene and depth, from which a hit reads its colour.
/// - The outputs of the stages before.
/// - The last frame's reflection, surface and held distance, with a filtering sampler.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ReflectionParameters<'a> {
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
  /// Specular of the sun and lamps under the shared BRDF, an empty texel without it.
  #[texture(d2, unfilterable)]
  pub specular_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub occlusion_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_surface: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_reach: GraphTexture,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub reflection: UniformBinding<ReflectionUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[texture(d2, unfilterable)]
  pub motion_target: GraphTexture,
  #[texture(d2, float)]
  pub source_scene: GraphTexture,
  #[texture(d2, depth)]
  pub source_depth: GraphTexture,
  #[texture(d2, unfilterable)]
  pub nearest_depth: GraphTexture,
  #[texture(d2, unfilterable)]
  pub blue_noise: GraphTexture,
  #[texture(d2, unfilterable)]
  pub traced: GraphTexture,
  #[texture(d2, unfilterable)]
  pub reprojected: GraphTexture,
  #[texture(d2, unfilterable)]
  pub variance: GraphTexture,
  #[texture(d2, float)]
  pub average: GraphTexture,
  #[texture(d2, unfilterable)]
  pub prefiltered: GraphTexture,
  #[texture(d2, float)]
  pub history_radiance: GraphTexture,
  #[texture(d2, float)]
  pub history_surface: GraphTexture,
  #[texture(d2, unfilterable)]
  pub history_held: GraphTexture,
  /// This frame's resolve, which the upscale brings to the frame's size, and the last frame's full-size history.
  #[texture(d2, unfilterable)]
  pub resolved: GraphTexture,
  #[texture(d2, float)]
  pub history_full: GraphTexture,
  /// Surface of each traced pixel, computed once a frame for the stages after the trace.
  #[texture(d2, unfilterable)]
  pub guide: GraphTexture,
  #[sampler(filtering)]
  pub history_sampler: &'a wgpu::Sampler,
}
