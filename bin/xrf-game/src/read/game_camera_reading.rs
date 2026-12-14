use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_game_movement::MovementCamera;

/// Camera as agents read it: position in metres, unit forward in engine space, and heading and pitch in degrees as the
/// readout shows them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameCameraReading {
  /// Position in metres.
  pub position_m: [f32; 3],
  /// Unit forward.
  pub forward: [f32; 3],
  /// Heading in degrees.
  pub heading_deg: f32,
  /// Pitch in degrees.
  pub pitch_deg: f32,
}

impl GameCameraReading {
  /// Creates the reading of `camera`.
  pub(crate) fn of(camera: &MovementCamera) -> Self {
    let heading: MovementHeading = camera.get_heading();

    Self {
      position_m: camera.position.to_array(),
      forward: camera.get_forward().to_array(),
      heading_deg: heading.yaw.to_degrees(),
      pitch_deg: heading.pitch.to_degrees(),
    }
  }
}
