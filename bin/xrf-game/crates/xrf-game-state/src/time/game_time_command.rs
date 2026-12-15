use serde::{Deserialize, Serialize};

/// Game time change, part of the game state, so taken by the loop at a tick, recorded and replayed.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameTimeCommand {
  /// Runs the day at `factor` game seconds per simulated second from now, as X-Ray `al_time_factor` sets it.
  SetFactor { factor: f32 },
  /// Advances game time to the next `time_of_day`, in game milliseconds since midnight, as X-Ray
  /// `level.change_game_time` does: never back, and not at all when already there. Computed from the time at the tick
  /// that takes it.
  AdvanceTo { time_of_day: u32 },
}
