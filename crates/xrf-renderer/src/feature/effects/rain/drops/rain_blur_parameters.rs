use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings of the refractive drops' blur: the image and the sampler that filters it.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(crate) struct RainBlurParameters<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[sampler(filtering)]
  pub source_sampler: &'a wgpu::Sampler,
}
