use std::time::Instant;

use serde::Serialize;

use crate::read::game_camera_reading::GameCameraReading;
use crate::view::game_free_flight::GameFreeFlight;

/// Where a free camera stands and faces, as an agent reads it, and how fast it flies: its camera as the camera readout
/// shows it, the boost aside from the speed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFreeCameraReading {
  /// Where it stands and faces.
  #[serde(flatten)]
  pub camera: GameCameraReading,
  /// How fast it flies, in metres a second, the boost aside.
  pub speed_m_per_s: f32,
}

impl GameFreeCameraReading {
  /// The reading of `flight` as it stands at `now`.
  pub(crate) fn of(flight: &GameFreeFlight, now: Instant) -> Self {
    Self {
      camera: GameCameraReading::of(&flight.get_camera(now)),
      speed_m_per_s: flight.get_speed(),
    }
  }
}
