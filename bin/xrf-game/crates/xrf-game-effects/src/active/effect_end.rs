use std::time::Duration;

use xrf_game_serialization::StateSerialize;

use crate::definition::effect_clock::EffectClock;
use crate::system::effect_time::EffectTime;

/// Moment an effect ends at, on the clock its definition names.
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub enum EffectEnd {
  /// Loop tick.
  #[state(tag = 0)]
  Simulation(u64),
  /// Game milliseconds since the start.
  #[state(tag = 1)]
  Game(u64),
}

impl EffectEnd {
  /// Creates the end of a `duration` on `clock` that starts at `now`.
  pub(crate) fn new(clock: EffectClock, duration: Duration, now: &EffectTime) -> Self {
    let start: Self = match clock {
      EffectClock::Simulation => Self::Simulation(now.simulation.tick),
      EffectClock::Game => Self::Game(now.game),
    };

    start.extend(duration, now)
  }

  /// Returns the end `duration` later, in whole ticks or whole game milliseconds, rounded up.
  pub(crate) fn extend(self, duration: Duration, now: &EffectTime) -> Self {
    match self {
      Self::Simulation(tick) => Self::Simulation(tick.saturating_add(now.simulation.count_ticks(duration))),
      Self::Game(elapsed) => {
        let length: u64 = u64::try_from(duration.as_nanos().div_ceil(1_000_000)).unwrap_or(u64::MAX);

        Self::Game(elapsed.saturating_add(length))
      }
    }
  }

  /// Returns the clock of the end.
  pub fn get_clock(self) -> EffectClock {
    match self {
      Self::Simulation(_) => EffectClock::Simulation,
      Self::Game(_) => EffectClock::Game,
    }
  }

  /// Returns whether `other` is an end on the same clock.
  pub(crate) fn is_same_clock(self, other: Self) -> bool {
    self.get_clock() == other.get_clock()
  }

  /// Returns whether the end has come at `now`.
  pub(crate) fn is_over(self, now: &EffectTime) -> bool {
    match self {
      Self::Simulation(tick) => now.simulation.tick >= tick,
      Self::Game(elapsed) => now.game >= elapsed,
    }
  }

  /// Returns the time left at `now`, on the clock of the end.
  pub fn get_remaining(self, now: &EffectTime) -> Duration {
    match self {
      Self::Simulation(tick) => {
        let ticks: u64 = tick.saturating_sub(now.simulation.tick);

        now
          .simulation
          .step
          .saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX))
      }
      Self::Game(elapsed) => Duration::from_millis(elapsed.saturating_sub(now.game)),
    }
  }
}
