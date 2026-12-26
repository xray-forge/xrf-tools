use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::snapshot::loop_frame::LoopFrame;

/// Frames, blend factor, pace and time to draw at one instant.
///
/// It is read once per render frame, so everything drawn shows the same moment, one tick behind the latest frame. With
/// one frame published, `previous` and `latest` are both that frame.
#[derive(Debug)]
pub struct LoopRead<F> {
  pub previous: Arc<LoopFrame<F>>,
  pub latest: Arc<LoopFrame<F>>,
  /// Blend factor from `0`, the previous frame, to `1`, the latest; `1` while the loop is paused.
  pub alpha: f32,
  /// Instant the latest frame's tick is due.
  pub latest_at: Instant,
  /// Whether the loop is held at the latest tick with no step running, so rate-driven playback should stop too.
  pub is_paused: bool,
  /// Loop time at the latest tick while a hold stands, stepping or not; `None` while the loop runs.
  pub held_at: Option<Duration>,
  /// Loop time drawn: `held_at` while a hold stands, else the time between both frames' ticks at `alpha`.
  ///
  /// Fades that follow it stop with the loop.
  pub drawn_time: Duration,
}

impl<F> LoopRead<F> {
  /// Returns whether a load was put in place between the two frames, so nothing should be blended between them.
  pub fn is_restored(&self) -> bool {
    self.latest.is_restored_since(&self.previous)
  }
}
