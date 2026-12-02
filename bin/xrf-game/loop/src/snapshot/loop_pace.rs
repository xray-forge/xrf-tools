use std::fmt;

use crate::thread::loop_pause_reason::LoopPauseReason;

/// Last published loop pace: running, held at a tick by named holds, or stepping under them toward the tick it stops
/// at. Presentation and the console read it from the snapshots each time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoopPace {
  /// Ticking at its rate with no holds.
  Running,
  /// Held at `tick` by `holds`, in the order taken.
  Paused { tick: u64, holds: Vec<LoopPauseReason> },
  /// Stepping under `holds` until `until` is published, then held there.
  Stepping { until: u64, holds: Vec<LoopPauseReason> },
}

impl LoopPace {
  /// Returns whether it ticks with no holds.
  pub fn is_running(&self) -> bool {
    matches!(self, Self::Running)
  }

  /// Returns whether it is held at a tick, after a step or without one.
  pub fn is_paused(&self) -> bool {
    matches!(self, Self::Paused { .. })
  }

  /// Returns the current holds; empty while running.
  pub fn get_holds(&self) -> &[LoopPauseReason] {
    match self {
      Self::Running => &[],
      Self::Paused { holds, .. } | Self::Stepping { holds, .. } => holds,
    }
  }

  /// Returns whether `reason` holds it, stepping or not.
  pub fn is_held_by(&self, reason: LoopPauseReason) -> bool {
    self.get_holds().contains(&reason)
  }

  /// Returns whether it is held still by `reason`, which a pause toggle for `reason` releases. Running or stepping, a
  /// toggle holds it instead, ending a step `reason` asked.
  pub fn is_still_by(&self, reason: LoopPauseReason) -> bool {
    self.is_paused() && self.is_held_by(reason)
  }
}

impl fmt::Display for LoopPace {
  /// Formats as `running`, `paused at tick 4210 by developer`, or `stepping to tick 4210`.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Running => formatter.write_str("running"),
      Self::Paused { tick, holds } => {
        let names: Vec<&str> = holds.iter().map(LoopPauseReason::get_name).collect();

        write!(formatter, "paused at tick {tick} by {}", names.join(", "))
      }
      Self::Stepping { until, .. } => write!(formatter, "stepping to tick {until}"),
    }
  }
}
