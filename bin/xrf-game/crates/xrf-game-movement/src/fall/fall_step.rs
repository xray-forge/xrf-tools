use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerState;

/// What a step of a fall did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FallStep {
  /// Engine-space velocity in m/s it goes on at.
  pub(crate) velocity: Vec3,
  /// Speed downwards in m/s it met whatever stopped it at; zero while rising.
  pub(crate) impact: f32,
  /// Whether ground holds it now.
  pub(crate) is_landed: bool,
  /// Where it stands and on what.
  pub(crate) after: CharacterControllerState,
}
