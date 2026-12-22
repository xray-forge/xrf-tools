/// How a creature section moves and how wide it is, read from its config (Unreal `MaxWalkSpeed`, `MaxAcceleration`,
/// `RotationRate`, `AgentRadius`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocomotionSettings {
  /// Walking speed forward in metres a second.
  pub max_walk_speed: f32,
  /// Running speed forward in metres a second.
  pub max_run_speed: f32,
  /// How fast it speeds up and slows down, in metres a second each second.
  pub acceleration: f32,
  /// Turning speed in radians a second.
  pub rotation_rate: f32,
  /// Distance from its middle to its side in metres.
  pub radius: f32,
}
