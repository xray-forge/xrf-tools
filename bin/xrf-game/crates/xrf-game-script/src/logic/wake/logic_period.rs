use std::time::Duration;

use serde::{Serialize, Serializer};

use crate::logic::wake::logic_clock::LogicClock;

/// Length of time that a rule or a transition waits for, on one clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogicPeriod {
  pub clock: LogicClock,
  pub length: Duration,
}

impl LogicPeriod {
  /// Returns `seconds` on `clock`.
  ///
  /// # Errors
  ///
  /// Returns the reason they are too many to count.
  pub(crate) fn read(clock: LogicClock, seconds: f32) -> Result<Self, String> {
    Duration::try_from_secs_f32(seconds)
      .map(|length| Self { clock, length })
      .map_err(|error| format!("cannot wait for {seconds} seconds: {error}"))
  }

  /// Returns whether it ends before `other` does from the same moment. Of two clocks nobody can tell.
  pub(crate) fn is_shorter_than(&self, other: &Self) -> bool {
    self.clock == other.clock && self.length < other.length
  }
}

impl Serialize for LogicPeriod {
  /// Writes the seconds, as `{ game: 7200.0 }` for those of the game's clock.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let seconds: f32 = self.length.as_secs_f32();

    match self.clock {
      LogicClock::Play => serializer.serialize_f32(seconds),
      LogicClock::Game => serializer.serialize_newtype_variant("LogicPeriod", 1, "game", &seconds),
    }
  }
}
