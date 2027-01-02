use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::weather::water::water_uniform::WaterUniform;

/// Inputs of water that reflects the sky besides the scene: the frame's lighting and depth, both skies, and the nearest
/// water.
#[derive(PassParameters)]
#[parameters(group = 3)]
pub(crate) struct WaterSurfaceParameters<'a> {
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
  /// Depth of the G-buffer, which the water is tested against and fades by.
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
}
