use std::sync::Arc;
use std::time::Instant;

use crate::snapshot::loop_frame::LoopFrame;

/// Frames presentation draws at an instant: the two frames it falls between, one tick behind the latest, and the blend
/// factor. With one frame published, both are that frame.
#[derive(Debug)]
pub struct LoopRead<F> {
  pub previous: Arc<LoopFrame<F>>,
  pub latest: Arc<LoopFrame<F>>,
  /// Blend factor from `0`, the previous frame, to `1`, the latest.
  pub alpha: f32,
  /// Instant the latest frame's tick is due.
  pub latest_at: Instant,
}
