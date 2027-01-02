use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::effects::distort::distort_uniform::DistortUniform;

/// Bindings of the distortion before the resolve: the frame, the distortion target that moves and blurs it, the
/// G-buffer's depth, past which nothing nearer is moved, the separable bloom it is blurred towards, and the strength.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(crate) struct DistortParameters<'a> {
  #[texture(d2, unfilterable)]
  pub frame: GraphTexture,
  #[texture(d2, unfilterable)]
  pub distortion: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, float)]
  pub bloom_target: GraphTexture,
  #[sampler(filtering)]
  pub bloom_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub distort: UniformBinding<DistortUniform>,
}
