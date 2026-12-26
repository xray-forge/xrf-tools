use serde::{Deserialize, Serialize};

/// Change of game time, applied at a tick, recorded and replayed.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameTimeCommand {
  /// Sets the day to run at `factor` game seconds per simulated second from now on (`al_time_factor`).
  SetFactor { factor: f32 },
  /// Advances to the next `time_of_day`, in game milliseconds since midnight (`level.change_game_time`).
  ///
  /// Time never goes back, and does not change when already there.
  AdvanceTo { time_of_day: u32 },
}
