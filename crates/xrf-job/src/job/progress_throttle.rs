use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Run clock that decides when the next snapshot is due and which thread sends it.
pub(crate) struct ProgressThrottle {
  started_at: Instant,
  interval: Duration,
  /// Milliseconds from `started_at` to the last emission; the thread that advances it emits.
  last_emit: AtomicU64,
}

impl ProgressThrottle {
  pub(crate) fn new(interval: Duration) -> Self {
    Self {
      started_at: Instant::now(),
      interval,
      last_emit: AtomicU64::new(0),
    }
  }

  /// Creates a throttle on the same clock that has not emitted yet.
  pub(crate) fn sharing_clock(&self) -> Self {
    Self {
      started_at: self.started_at,
      interval: self.interval,
      last_emit: AtomicU64::new(0),
    }
  }

  /// Returns the time since the run started.
  pub(crate) fn elapsed(&self) -> Duration {
    self.started_at.elapsed()
  }

  /// Returns whether every unit is reported, as tests of the report sequence need.
  pub(crate) fn is_immediate(&self) -> bool {
    self.interval.is_zero()
  }

  /// Returns whether a report is due and this thread sends it.
  pub(crate) fn claim(&self) -> bool {
    let elapsed: u64 = self.elapsed_millis();
    let last: u64 = self.last_emit.load(Ordering::Relaxed);

    if elapsed.saturating_sub(last) < self.interval.as_millis() as u64 {
      return false;
    }

    // A thread that loses the exchange skips its report, as the winner describes the same stack.
    self
      .last_emit
      .compare_exchange(last, elapsed, Ordering::AcqRel, Ordering::Relaxed)
      .is_ok()
  }

  /// Restarts the interval, after a report that was not throttled.
  pub(crate) fn stamp(&self) {
    self.last_emit.store(self.elapsed_millis(), Ordering::Relaxed);
  }

  fn elapsed_millis(&self) -> u64 {
    self.started_at.elapsed().as_millis() as u64
  }
}
