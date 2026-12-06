/// How fast a creature section moves and turns, read from its config (Unreal `MaxWalkSpeed`, `RotationRate`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocomotionSettings {
  /// Walking speed forward in metres a second.
  pub max_walk_speed: f32,
  /// Running speed forward in metres a second.
  pub max_run_speed: f32,
  /// Turning speed in radians a second.
  pub rotation_rate: f32,
}
