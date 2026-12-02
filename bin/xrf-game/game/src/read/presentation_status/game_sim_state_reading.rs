use serde::Serialize;
use xrf_game_loop::{LoopPace, LoopPauseReason};

/// How the running game's loop moves, as an agent reads it: `running`, `paused` or `stepping`, the names of the
/// reasons that pause it (each asker's own, as `developer`), and the tick a step holds still at, null unless one runs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSimStateReading {
  /// `running`, `paused` or `stepping`.
  pub kind: &'static str,
  /// The pause reasons standing, by name, in the order they were taken; empty while it runs.
  pub pause_reasons: Vec<&'static str>,
  /// The tick a step runs to and holds still at, null unless it steps.
  pub until_tick: Option<u64>,
}

impl GameSimStateReading {
  /// How a loop ticking with no pause reason standing is read.
  const RUNNING: &'static str = "running";

  /// How a loop held still is read.
  const PAUSED: &'static str = "paused";

  /// How a loop stepping toward a tick is read.
  const STEPPING: &'static str = "stepping";

  /// The reading of `sim_state`.
  pub(crate) fn of(sim_state: &LoopPace) -> Self {
    Self {
      kind: match sim_state {
        LoopPace::Running => Self::RUNNING,
        LoopPace::Paused { .. } => Self::PAUSED,
        LoopPace::Stepping { .. } => Self::STEPPING,
      },
      pause_reasons: sim_state.get_holds().iter().map(LoopPauseReason::get_name).collect(),
      until_tick: match sim_state {
        LoopPace::Stepping { until, .. } => Some(*until),
        LoopPace::Running | LoopPace::Paused { .. } => None,
      },
    }
  }
}
