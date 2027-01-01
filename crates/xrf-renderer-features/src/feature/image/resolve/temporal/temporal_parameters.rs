use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;

/// Parameters of the temporal resolve: the drawn frame, its depth and motion, the last history and its sampler, the
/// uniform, the frame from before the water and blended surfaces, and each pixel's flicker.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct TemporalParameters<'a> {
  #[texture(d2, unfilterable)]
  pub frame: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, float)]
  pub history: GraphTexture,
  #[sampler(filtering)]
  pub history_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub temporal: UniformBinding<TemporalUniform>,
  #[texture(d2, unfilterable)]
  pub motion_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub opaque: GraphTexture,
  #[texture(d2, unfilterable)]
  pub flicker_history: GraphTexture,
}
