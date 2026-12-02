use std::time::{Duration, Instant};

/// Real-time schedule of ticks: tick `k` is due at `anchor + k × step`. Frames carry their tick's instant rather than
/// the step time, so drawing between frames stays smooth even when a step runs late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopClock {
  anchor: Instant,
  step: Duration,
}

impl LoopClock {
  /// Default ticks per second: X-Ray's physics step of 0.01 s (`xrPhysics/Physics.cpp`), so physics steps once per
  /// tick.
  pub const DEFAULT_TICK_RATE: u32 = 100;

  /// Creates a clock with tick 0 at `anchor` and `tick_rate` ticks per second, at least one.
  pub fn new(anchor: Instant, tick_rate: u32) -> Self {
    Self {
      anchor,
      step: Duration::from_secs(1) / tick_rate.max(1),
    }
  }

  /// Returns the time between ticks.
  pub fn get_step(&self) -> Duration {
    self.step
  }

  /// Returns when `tick` is due.
  pub fn get_instant(&self, tick: u64) -> Instant {
    let nanoseconds: u128 = self.step.as_nanos() * u128::from(tick);

    self.anchor + Duration::from_nanos(u64::try_from(nanoseconds).unwrap_or(u64::MAX))
  }

  /// Returns the last tick due at or before `now`; 0 before the anchor.
  pub fn get_tick_at(&self, now: Instant) -> u64 {
    let elapsed: u128 = now.saturating_duration_since(self.anchor).as_nanos();

    u64::try_from(elapsed / self.step.as_nanos().max(1)).unwrap_or(u64::MAX)
  }

  /// Moves the anchor so `tick` is due at `now`, dropping lost time instead of catching up all at once.
  pub fn slip(&mut self, tick: u64, now: Instant) {
    let behind: Duration = self.get_instant(tick).saturating_duration_since(self.anchor);

    self.anchor = now.checked_sub(behind).unwrap_or(now);
  }
}
