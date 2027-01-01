use std::time::{Duration, Instant};

/// Real-time schedule of ticks: each is due a step after the one before, counted from the anchored tick.
///
/// Frames carry the instant their tick was due rather than when it ran, so drawing stays smooth when a step runs late.
/// The anchored tick is the last one the loop slipped to, not tick 0: not every platform has an [`Instant`] before the
/// machine started, and the ticks of a loaded save may span more time than the machine has run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopClock {
  /// Tick the clock counts from.
  tick: u64,
  /// Time `tick` is due.
  anchor: Instant,
  step: Duration,
}

impl LoopClock {
  /// Default ticks per second. It matches X-Ray's physics step of 0.01 s (`xrPhysics/Physics.cpp`), so physics steps
  /// once per tick.
  pub const DEFAULT_TICK_RATE: u32 = 100;

  /// Creates a clock with tick 0 due at `anchor` and `tick_rate` ticks per second, at least one.
  pub fn new(anchor: Instant, tick_rate: u32) -> Self {
    Self {
      tick: 0,
      anchor,
      step: Duration::from_secs(1) / tick_rate.max(1),
    }
  }

  /// Returns the time between ticks.
  pub fn get_step(&self) -> Duration {
    self.step
  }

  /// Returns when `tick` is due; a tick before the anchored one counts as it.
  pub fn get_instant(&self, tick: u64) -> Instant {
    let nanoseconds: u128 = self.step.as_nanos() * u128::from(tick.saturating_sub(self.tick));

    self.anchor + Duration::from_nanos(u64::try_from(nanoseconds).unwrap_or(u64::MAX))
  }

  /// Returns the last tick due at or before `now`, at least the anchored one.
  pub fn get_tick_at(&self, now: Instant) -> u64 {
    let elapsed: u128 = now.saturating_duration_since(self.anchor).as_nanos();
    let ticks: u64 = u64::try_from(elapsed / self.step.as_nanos().max(1)).unwrap_or(u64::MAX);

    self.tick.saturating_add(ticks)
  }

  /// Counts from `tick` on, due at `now`, dropping lost time instead of catching up.
  pub fn slip(&mut self, tick: u64, now: Instant) {
    self.tick = tick;
    self.anchor = now;
  }
}
