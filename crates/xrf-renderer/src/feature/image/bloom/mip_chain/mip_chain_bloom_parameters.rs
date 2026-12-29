use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::bloom::mip_chain::mip_chain_bloom_uniform::MipChainBloomUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Parameters of a mip-chain bloom stage: its source image, the coarser halving a doubling adds, the sampler, the depth
/// and marks by which the build finds sky and self-lit surfaces, and the uniform.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct MipChainBloomParameters<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[texture(d2, float)]
  pub coarser: GraphTexture,
  #[sampler(filtering)]
  pub source_sampler: &'a wgpu::Sampler,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[uniform]
  pub bloom: UniformBinding<MipChainBloomUniform>,
  /// Frame's lighting, by whose fog the build treats fully fogged light as sky.
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
