use std::time::Instant;

use serde::Serialize;

use crate::read::game_camera_reading::GameCameraReading;
use crate::view::game_free_flight::GameFreeFlight;

/// Free camera as agents read it: camera as the readout shows it and flight speed without boost.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFreeCameraReading {
  /// Position and facing.
  #[serde(flatten)]
  pub camera: GameCameraReading,
  /// Flight speed in metres per second, without boost.
  pub speed_m_per_s: f32,
}

impl GameFreeCameraReading {
  /// Creates the reading of `flight` at `now`.
  pub(crate) fn of(flight: &GameFreeFlight, now: Instant) -> Self {
    Self {
      camera: GameCameraReading::of(&flight.get_camera(now)),
      speed_m_per_s: flight.get_speed(),
    }
  }
}
