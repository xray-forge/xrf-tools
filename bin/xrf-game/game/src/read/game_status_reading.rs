use serde::Serialize;

use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::state::game_status::GameStatus;

/// Where the game stands, as an agent reads it from one status read, the read the console's `status` says as lines:
/// the level, the tick, the time of day as a clock shows it and in game seconds since midnight, the time factor, the
/// camera, where A-Life stands, and whether a replay plays.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusReading<'a> {
  pub level: &'a str,
  pub tick: u64,
  pub time_of_day: String,
  pub time_of_day_s: f32,
  /// Game seconds a real second.
  pub time_factor: f32,
  pub camera: GameCameraReading,
  pub alife: GameAlifeStatusReading,
  /// Whether a recorded session replays, letting live commands go.
  pub is_replaying: bool,
}

impl<'a> GameStatusReading<'a> {
  /// The reading of `status` in the game showing `level`, replaying a session or not by `is_replaying`.
  pub(crate) fn of(status: &GameStatus, level: &'a str, is_replaying: bool) -> Self {
    Self {
      level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying,
    }
  }
}
