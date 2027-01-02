use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_deadline::LogicDeadline;

/// Moment of a game on both clocks that logic waits by.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LogicMoment {
  pub tick: u64,
  /// Game milliseconds since the start of the game.
  pub game_time: u64,
}

impl LogicMoment {
  /// Returns whether `deadline` has come.
  pub(crate) fn has_reached(&self, deadline: LogicDeadline) -> bool {
    deadline.at <= self.get(deadline.clock)
  }

  /// Returns what `clock` shows: a tick, or game milliseconds.
  pub(crate) fn get(&self, clock: LogicClock) -> u64 {
    match clock {
      LogicClock::Play => self.tick,
      LogicClock::Game => self.game_time,
    }
  }
}
