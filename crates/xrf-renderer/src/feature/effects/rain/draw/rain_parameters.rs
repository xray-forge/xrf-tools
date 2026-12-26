use xrf_math::glam::Vec4;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::effects::rain::rain_uniform::RainUniform;

/// Bindings of the rain's streaks and splashes: the rain, the depth and pyramid of its cover, the level water's depth,
/// the level surface's lowest heights, the frame's puddles, which a landing rings in, and the streak's and the splash's
/// textures and model.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct RainParameters<'a> {
  #[uniform]
  pub rain: UniformBinding<RainUniform>,
  #[texture(d2, depth)]
  pub cover: GraphTexture,
  #[texture(d2, unfilterable)]
  pub cover_pyramid: GraphTexture,
  #[texture(d2, depth)]
  pub surface_water: GraphTexture,
  #[texture(d2, unfilterable)]
  pub surface_lowest: GraphTexture,
  #[texture(d2, unfilterable)]
  pub puddles: GraphTexture,
  #[texture(d2, float)]
  pub streak_texture: GraphTexture,
  #[texture(d2, float)]
  pub splash_texture: GraphTexture,
  #[sampler(filtering)]
  pub rain_sampler: &'a wgpu::Sampler,
  #[storage]
  pub splash_vertices: StorageArray<Vec4>,
  #[storage]
  pub splash_indices: StorageArray<u32>,
}
