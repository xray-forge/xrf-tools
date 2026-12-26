use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerState;

/// Result of one step of a fall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FallStep {
  /// Engine-space velocity in m/s after the step.
  pub(crate) velocity: Vec3,
  /// Downward speed in m/s before the step's move; zero while rising.
  pub(crate) impact: f32,
  /// Whether ground holds the creature.
  pub(crate) is_landed: bool,
  /// Place and ground of the character after the move.
  pub(crate) after: CharacterControllerState,
}
