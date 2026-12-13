use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::snapshot::loop_frame::LoopFrame;

/// Frames presentation draws at an instant, read once per render frame so all it draws stands at one moment of the
/// loop: the two frames it falls between, one tick behind the latest, the blend factor, and the loop's pace and time
/// at that moment. With one frame published, both are that frame.
#[derive(Debug)]
pub struct LoopRead<F> {
  pub previous: Arc<LoopFrame<F>>,
  pub latest: Arc<LoopFrame<F>>,
  /// Blend factor from `0`, the previous frame, to `1`, the latest; `1` while the loop is paused, which draws the
  /// latest tick.
  pub alpha: f32,
  /// Instant the latest frame's tick is due.
  pub latest_at: Instant,
  /// Whether the loop is held still at the latest tick with no step running: what moves with it stands, and what plays
  /// by rate plays at none.
  pub is_paused: bool,
  /// The loop's own time while a hold stands, stepping or not: the latest tick's, so a step moves it on by exactly its
  /// ticks; `None` while it runs.
  pub held_at: Option<Duration>,
  /// The loop's own time drawn: `held_at` while a hold stands, else between the two frames' ticks by `alpha`, so what
  /// fades by it holds with the loop.
  pub drawn_time: Duration,
}

impl<F> LoopRead<F> {
  /// Returns whether a load was put in place between the two frames, so nothing in the latest moved from the previous.
  pub fn is_restored(&self) -> bool {
    self.latest.is_restored_since(&self.previous)
  }
}
