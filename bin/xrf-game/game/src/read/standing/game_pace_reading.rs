use serde::Serialize;
use xrf_game_loop::{LoopPace, LoopPauseReason};

/// How the running game's loop moves, as an agent reads it: `running`, `paused` or `stepping`, the names of the holds
/// that pause it (each asker's own, as `developer`), and the tick a step holds still at, null unless one runs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamePaceReading {
  /// `running`, `paused` or `stepping`.
  pub kind: &'static str,
  /// The holds standing, by name, in the order they were taken; empty while it runs.
  pub holds: Vec<&'static str>,
  /// The tick a step runs to and holds still at, null unless it steps.
  pub until_tick: Option<u64>,
}

impl GamePaceReading {
  /// How a loop ticking with no hold standing is read.
  const RUNNING: &'static str = "running";

  /// How a loop held still is read.
  const PAUSED: &'static str = "paused";

  /// How a loop stepping toward a tick is read.
  const STEPPING: &'static str = "stepping";

  /// The reading of `pace`.
  pub(crate) fn of(pace: &LoopPace) -> Self {
    Self {
      kind: match pace {
        LoopPace::Running => Self::RUNNING,
        LoopPace::Paused { .. } => Self::PAUSED,
        LoopPace::Stepping { .. } => Self::STEPPING,
      },
      holds: pace.get_holds().iter().map(LoopPauseReason::get_name).collect(),
      until_tick: match pace {
        LoopPace::Stepping { until, .. } => Some(*until),
        LoopPace::Running | LoopPace::Paused { .. } => None,
      },
    }
  }
}
