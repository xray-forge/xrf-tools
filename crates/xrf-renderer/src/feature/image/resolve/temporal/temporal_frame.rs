use xrf_math::glam::{Mat4, Vec2};

/// Inputs of one frame's temporal antialiasing: this and the last view projection, the last view, the jitter, whether
/// the history holds a frame, and the factor that brings the history to this frame's exposure.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TemporalFrame {
  pub current: Mat4,
  pub previous: Mat4,
  pub previous_view: Mat4,
  pub jitter: Vec2,
  pub is_history_valid: bool,
  pub history_scale: f32,
}
