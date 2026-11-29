use serde::Serialize;
use xrf_game_movement::{MovementCamera, MovementHeading};

/// Where the camera stands and which way it faces, as an agent reads it: its position and its unit forward in engine
/// space, and its heading and pitch in degrees, as the camera readout shows them. A view, as the camera holds a
/// rotation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameCameraReading {
  pub position: [f32; 3],
  pub forward: [f32; 3],
  pub heading_deg: f32,
  pub pitch_deg: f32,
}

impl GameCameraReading {
  /// The reading of `camera`.
  pub(crate) fn of(camera: &MovementCamera) -> Self {
    let heading: MovementHeading = camera.get_heading();

    Self {
      position: camera.position.to_array(),
      forward: camera.get_forward().to_array(),
      heading_deg: heading.yaw.to_degrees(),
      pitch_deg: heading.pitch.to_degrees(),
    }
  }
}
