use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::feature::weather::water::water_uniform::WaterUniform;

/// Inputs of the refractive water's surface besides the scene.
///
/// Those of water that reflects the sky, the scene before the water, the reflection blurred and clear, the sun's
/// visibility, the maps, and the rings of the refractive drops.
#[derive(PassParameters)]
#[parameters(group = 3)]
pub(crate) struct RefractiveWaterParameters<'a> {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
  #[uniform]
  pub refractive: UniformBinding<RefractiveWaterUniform>,
  /// Depth of the G-buffer, which the water is tested against and grows turbid by.
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_0: GraphTexture,
  #[texture(cube, float)]
  pub sky_cube_1: GraphTexture,
  #[sampler(filtering)]
  pub sky_clamp: &'a wgpu::Sampler,
  /// Depth of the nearest water at each pixel, from the depth pass; only that surface is drawn.
  #[texture(d2, depth)]
  pub nearest_water: GraphTexture,
  /// Scene before the water, which the water refracts.
  #[texture(d2, float)]
  pub water_scene: GraphTexture,
  /// Reflection blurred at half size, then clear, then the noise that mixes the two.
  #[texture(d2, float)]
  pub reflection_blurred: GraphTexture,
  #[texture(d2, float)]
  pub reflection_clear: GraphTexture,
  #[texture(d2, float)]
  pub perlin_map: GraphTexture,
  /// Visibility of the sun at each pixel of the scene, which places the sunlight on the bottom.
  #[texture(d2, float)]
  pub sun_seen: GraphTexture,
  /// Maps of the waves' normals, the wind layer, the caustics, the waves' height and the rain's ripples.
  #[texture(d2, float)]
  pub wave_map: GraphTexture,
  #[texture(d2, float)]
  pub wind_map: GraphTexture,
  #[texture(d2, float)]
  pub caustics_map: GraphTexture,
  #[texture(d2, float)]
  pub height_map: GraphTexture,
  #[texture(d2, float)]
  pub ripple_map: GraphTexture,
  #[texture(d2, float)]
  pub rain_rings: GraphTexture,
}
