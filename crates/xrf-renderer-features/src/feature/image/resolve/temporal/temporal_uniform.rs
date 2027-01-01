use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::resolve::temporal::temporal_frame::TemporalFrame;

/// Uniform of the temporal resolve, matching WGSL's `Temporal`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Temporal")]
pub(crate) struct TemporalUniform {
  pub current: Mat4,
  pub previous: Mat4,
  pub previous_view: Mat4,
  pub params: Vec4,
  /// Factor in `x` that brings the history to this frame's pre-exposure.
  pub exposure: Vec4,
}

impl TemporalUniform {
  /// Smallest share of this frame in a pixel, so the history averages roughly its inverse in frames.
  pub(crate) const CURRENT_WEIGHT: f32 = 0.1;

  pub(crate) fn new(frame: TemporalFrame) -> Self {
    Self {
      current: frame.current,
      previous: frame.previous,
      previous_view: frame.previous_view,
      params: Vec4::new(
        frame.jitter.x,
        frame.jitter.y,
        f32::from(u8::from(frame.is_history_valid)),
        Self::CURRENT_WEIGHT,
      ),
      exposure: Vec4::new(frame.history_scale, 0.0, 0.0, 0.0),
    }
  }
}
