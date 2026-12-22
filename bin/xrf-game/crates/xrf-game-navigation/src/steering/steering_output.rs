use xrf_game_contract::MovementHeading;
use xrf_math::glam::Vec3;

/// What a creature asks of its body this tick, already within its speed and turning rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteeringOutput {
  /// Engine-space velocity along the ground in metres a second.
  pub velocity: Vec3,
  /// Where it faces, apart from its way.
  pub heading: MovementHeading,
}
