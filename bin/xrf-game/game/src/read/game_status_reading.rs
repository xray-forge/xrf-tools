use std::time::Instant;

use serde::Serialize;

use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::state::game_status::GameStatus;
use crate::view::game_followed::GameFollowed;

/// Where the game stands, as an agent reads it from one status read, the read the console's `status` says as lines:
/// the level, the tick, the time of day as a clock shows it and in game seconds since midnight, the time factor, the
/// actor's camera, what the view follows and the free camera while one flies, where A-Life stands, and whether a
/// replay plays.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusReading<'a> {
  pub level: &'a str,
  pub tick: u64,
  pub time_of_day: String,
  pub time_of_day_s: f32,
  /// Game seconds a real second.
  pub time_factor: f32,
  /// The actor's camera, as the loop's state holds it, whatever the view follows.
  pub camera: GameCameraReading,
  /// What the view follows: `actor` or `free`.
  pub view: &'static str,
  /// The free camera as it stood as the read was taken, none while none flies.
  pub free_camera: Option<GameFreeCameraReading>,
  pub alife: GameAlifeStatusReading,
  /// Whether a recorded session replays, letting live commands go.
  pub is_replaying: bool,
}

impl<'a> GameStatusReading<'a> {
  /// The reading of `status` in the game showing `level`, replaying a session or not by `is_replaying`, the view
  /// following the actor.
  pub(crate) fn of(status: &GameStatus, level: &'a str, is_replaying: bool) -> Self {
    Self {
      level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      view: GameFollowed::Actor.get_name(),
      free_camera: None,
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying,
    }
  }

  /// This reading with the view following `followed`, a free camera's taken where it stood at `now`.
  pub(crate) fn with_view(self, followed: &GameFollowed, now: Instant) -> Self {
    Self {
      view: followed.get_name(),
      free_camera: followed
        .get_flight()
        .map(|flight| GameFreeCameraReading::of(flight, now)),
      ..self
    }
  }
}
