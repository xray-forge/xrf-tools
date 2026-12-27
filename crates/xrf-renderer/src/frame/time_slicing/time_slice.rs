use std::time::{Duration, Instant};

/// Render thread time that a frame's queues share, for work the scheduler cannot weigh by GPU time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSlice {
  started: Instant,
  length: Duration,
}

impl TimeSlice {
  /// Starts a slice of `length` now.
  pub(crate) fn start(length: Duration) -> Self {
    Self {
      started: Instant::now(),
      length,
    }
  }

  pub(crate) fn is_over(&self) -> bool {
    self.started.elapsed() >= self.length
  }
}
