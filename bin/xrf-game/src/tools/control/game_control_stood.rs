use xrf_game_movement::MovementCamera;

/// Result of placing a pose: the camera, and for the actor's pose the loop's answer (`GameControlPose::stand_camera`).
#[derive(Debug)]
pub(crate) struct GameControlStood<T> {
  /// Placed camera in engine space.
  pub camera: MovementCamera,
  /// Answer to sending the actor's pose; `None` for a free camera.
  pub sent: Option<T>,
}
