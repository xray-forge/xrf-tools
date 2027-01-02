use std::time::Duration;

use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_deadline::LogicDeadline;
use crate::logic::wake::logic_moment::LogicMoment;
use crate::logic::wake::logic_period::LogicPeriod;

/// Time at which the logic runs a tick.
#[derive(Clone, Copy, Debug)]
pub struct LogicTime {
  pub now: LogicMoment,
  /// Game milliseconds at the end of the last tick. What had ended by then was looked at in its tick, and time may have
  /// jumped since.
  pub last_game_time: u64,
  /// Simulated time of a tick.
  pub step: Duration,
}

impl LogicTime {
  /// Returns the ticks of `time` in ticks of `step`, at least one.
  pub fn count_ticks(time: Duration, step: Duration) -> u64 {
    let step: u128 = step.as_nanos().max(1);
    // Rounded, as the seconds of a definition are an `f32`, often just below what is written.
    let ticks: u128 = ((time.as_nanos() + step / 2) / step).max(1);

    u64::try_from(ticks).unwrap_or(u64::MAX)
  }

  /// Returns the moment the logic last ran at.
  pub(crate) fn get_last(&self) -> LogicMoment {
    LogicMoment {
      tick: self.now.tick.saturating_sub(1),
      game_time: self.last_game_time,
    }
  }

  /// Returns when `period`, counted from `since`, ends.
  pub(crate) fn find_end(&self, period: LogicPeriod, since: LogicMoment) -> LogicDeadline {
    LogicDeadline {
      clock: period.clock,
      at: since.get(period.clock).saturating_add(self.count(period)),
    }
  }

  /// Returns the first end later than `after` of the periods that follow each other from `since`. A clock that jumped
  /// over several ends them once.
  pub(crate) fn find_interval_end(&self, period: LogicPeriod, since: LogicMoment, after: LogicMoment) -> LogicDeadline {
    let (length, since): (u64, u64) = (self.count(period), since.get(period.clock));
    let ended: u64 = after.get(period.clock).saturating_sub(since) / length;

    LogicDeadline {
      clock: period.clock,
      at: since.saturating_add(length.saturating_mul(ended.saturating_add(1))),
    }
  }

  /// Returns the length of `period` as its clock counts, at least one.
  fn count(&self, period: LogicPeriod) -> u64 {
    match period.clock {
      LogicClock::Play => Self::count_ticks(period.length, self.step),
      LogicClock::Game => Self::count_ticks(period.length, Duration::from_millis(1)),
    }
  }
}
