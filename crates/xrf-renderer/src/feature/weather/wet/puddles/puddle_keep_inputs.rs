use xrf_renderer_core::UniformBinding;

use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Inputs of deciding the puddles besides the sites: the wet surfaces' settings, and the regional noise with its
/// sampler.
pub(crate) struct PuddleKeepInputs<'a> {
  pub wet: UniformBinding<WetUniform>,
  pub noise: &'a wgpu::TextureView,
  pub sampler: &'a wgpu::Sampler,
}
