/// Local lights' shadow atlas as a pass reads it: the opaque casters, the translucent casters in the same squares, and
/// the filtered comparison sampler of both.
#[derive(Clone, Copy)]
pub(crate) struct LightShadowAtlas<'a> {
  pub view: &'a wgpu::TextureView,
  pub translucents: &'a wgpu::TextureView,
  pub sampler: &'a wgpu::Sampler,
}
