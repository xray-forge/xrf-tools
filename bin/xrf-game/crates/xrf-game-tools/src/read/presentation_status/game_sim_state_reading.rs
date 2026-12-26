use serde::Serialize;
use xrf_game_loop::{LoopPace, LoopPauseReason};

/// Loop simulation state as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSimStateReading {
  /// `running`, `paused` or `stepping`.
  pub(crate) kind: &'static str,
  /// Names of the active pause reasons, such as `developer`, in the order taken; empty while running.
  pub(crate) pause_reasons: Vec<&'static str>,
  /// Tick at which a step ends and the loop pauses; null unless stepping.
  pub(crate) until_tick: Option<u64>,
}

impl GameSimStateReading {
  /// Kind of a loop that ticks without a pause reason.
  const RUNNING: &'static str = "running";

  /// Kind of a paused loop.
  const PAUSED: &'static str = "paused";

  /// Kind of a loop stepping to a tick.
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
