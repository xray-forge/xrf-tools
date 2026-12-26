use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Bindings of deciding this frame's puddles: the sites, the regional noise with its sampler, the wet surfaces'
/// settings, and one puddle a cell to write.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct PuddleKeepParameters<'a> {
  #[binding(6)]
  #[texture(d2, unfilterable)]
  pub kept_sites: GraphTexture,
  #[texture(d2, float)]
  pub region_noise: GraphTexture,
  #[sampler(filtering)]
  pub noise_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub wet: UniformBinding<WetUniform>,
  #[storage_texture(d2, rgba32float, write)]
  pub puddles: GraphTexture,
}
