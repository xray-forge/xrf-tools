use serde::Serialize;
use xrf_game_loop::{LoopPace, LoopPauseReason};

/// Loop simulation state as agents read it: kind, pause reason names (such as `developer`) and the step target tick.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSimStateReading {
  /// `running`, `paused` or `stepping`.
  pub(crate) kind: &'static str,
  /// Active pause reasons by name, in the order taken; empty while running.
  pub(crate) pause_reasons: Vec<&'static str>,
  /// Tick a step runs to and holds at; null unless stepping.
  pub(crate) until_tick: Option<u64>,
}

impl GameSimStateReading {
  /// Kind of a loop ticking with no pause reason.
  const RUNNING: &'static str = "running";

  /// Kind of a loop held still.
  const PAUSED: &'static str = "paused";

  /// Kind of a loop stepping toward a tick.
  const STEPPING: &'static str = "stepping";

  /// Creates the reading of `sim_state`.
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
