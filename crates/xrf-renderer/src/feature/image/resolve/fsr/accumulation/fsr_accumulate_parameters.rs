use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;

/// Parameters of FSR's accumulation: the drawn frame, dilated motion, masks, luma instability, half-size farthest
/// depth, new locks, and the last frame's history.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct FsrAccumulateParameters<'a> {
  #[uniform]
  pub fsr: UniformBinding<FsrUniform>,
  #[texture(d2, unfilterable)]
  pub color: GraphTexture,
  #[texture(d2, unfilterable)]
  pub dilated_motion: GraphTexture,
  #[texture(d2, float)]
  pub masks: GraphTexture,
  #[texture(d2, float)]
  pub luma_instability: GraphTexture,
  #[texture(d2, float)]
  pub farthest_depth: GraphTexture,
  #[texture(d2, unfilterable)]
  pub new_locks: GraphTexture,
  #[texture(d2, unfilterable)]
  pub history: GraphTexture,
  #[sampler(filtering)]
  pub linear_sampler: &'a wgpu::Sampler,
}
