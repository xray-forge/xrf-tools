use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Inputs of the wet patches.
///
/// The G-buffer's depth, albedo, normals, material marks and relief, the rain shadow map with its pyramid, the slanted
/// rain on the ground, the level surface's lowest heights, puddles and water, the splash volume and the flow, the
/// ripples, noise and normals of the puddles, the refractive drops' rings, and the settings.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct WetPatchParameters<'a> {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub relief_target: GraphTexture,
  #[texture(d2, depth)]
  pub cover: GraphTexture,
  #[texture(d2, unfilterable)]
  pub cover_pyramid: GraphTexture,
  #[texture(d2, unfilterable)]
  pub slanted_rain: GraphTexture,
  #[texture(d2, unfilterable)]
  pub surface_lowest: GraphTexture,
  #[texture(d2, unfilterable)]
  pub puddles: GraphTexture,
  #[texture(d2, depth)]
  pub surface_water: GraphTexture,
  #[texture(d2_array, float)]
  pub splash: GraphTexture,
  #[texture(d2, float)]
  pub flow: GraphTexture,
  #[texture(d2, float)]
  pub ripples: GraphTexture,
  #[texture(d2, float)]
  pub puddle_noise: GraphTexture,
  #[texture(d2, float)]
  pub puddle_normal: GraphTexture,
  #[texture(d2, float)]
  pub rain_rings: GraphTexture,
  #[sampler(filtering)]
  pub wet_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub wet: UniformBinding<WetUniform>,
}
