/// The local lights' shadow atlas as a pass reads it: its view, its faces' translucent casters square for square, and
/// the sampler comparing a depth with either between four texels.
#[derive(Clone, Copy)]
pub(crate) struct LightShadowAtlas<'a> {
  pub view: &'a wgpu::TextureView,
  pub translucents: &'a wgpu::TextureView,
  pub sampler: &'a wgpu::Sampler,
}
