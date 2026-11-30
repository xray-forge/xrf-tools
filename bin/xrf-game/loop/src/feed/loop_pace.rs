use std::fmt;

use crate::thread::loop_pause_reason::LoopPauseReason;

/// How the loop moves, as it last published it: ticking at its rate; held still at a tick by the named holds standing;
/// or stepping under them toward the tick it holds still at again. Nobody keeps a copy: presentation and the console
/// read it from the feed each time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoopPace {
  /// Ticking at its rate, no hold standing.
  Running,
  /// Held still at `tick` by `holds`, in the order they were taken.
  Paused { tick: u64, holds: Vec<LoopPauseReason> },
  /// Stepping under `holds` until `until` is published, then held still there.
  Stepping { until: u64, holds: Vec<LoopPauseReason> },
}

impl LoopPace {
  /// Whether it ticks with no hold standing.
  pub fn is_running(&self) -> bool {
    matches!(self, Self::Running)
  }

  /// Whether it stands still at a tick, a step it ran ended there or none ran.
  pub fn is_paused(&self) -> bool {
    matches!(self, Self::Paused { .. })
  }

  /// The holds standing, none while it runs.
  pub fn get_holds(&self) -> &[LoopPauseReason] {
    match self {
      Self::Running => &[],
      Self::Paused { holds, .. } | Self::Stepping { holds, .. } => holds,
    }
  }

  /// Whether `reason` holds it, stepping or still.
  pub fn is_held_by(&self, reason: LoopPauseReason) -> bool {
    self.get_holds().contains(&reason)
  }

  /// Whether it stands still held by `reason`: what a switch of `reason`'s pause lets go. Running or stepping, the
  /// game moves, so a switch holds it where it stands, ending a step `reason` asked.
  pub fn is_still_by(&self, reason: LoopPauseReason) -> bool {
    self.is_paused() && self.is_held_by(reason)
  }
}

impl fmt::Display for LoopPace {
  /// `running`, `paused at tick 4210 by developer`, or `stepping to tick 4210`.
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
