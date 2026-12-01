use xrf_game_movement::MovementCamera;

/// What standing a pose did: the camera stood, and for the actor's pose what handing the loop its command answered
/// (`GameControlPose::stand_camera`), none for a free camera's, which sends the loop nothing.
#[derive(Debug)]
pub(crate) struct GameControlStood<T> {
  /// The camera as stood, in the engine's space.
  pub camera: MovementCamera,
  /// What sending the actor's pose answered, none for a free camera's.
  pub sent: Option<T>,
}
