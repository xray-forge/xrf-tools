use serde::{Deserialize, Serialize};

/// A change to the game's time, the game's state, so taken by the loop at a tick, recorded and replayed.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameTimeCommand {
  /// Runs the day at `factor` game seconds a simulated second from now, as X-Ray's `al_time_factor` sets it.
  SetFactor { factor: f32 },
  /// Moves the game's time forward to the next `time_of_day`, in game milliseconds since midnight, as X-Ray's
  /// `level.change_game_time` moves it: never back, and where the day stands at it already, not at all. Worked out from
  /// the time the tick finds, so what a line typed earlier read of the clock does not matter.
  AdvanceTo { time_of_day: u32 },
}
