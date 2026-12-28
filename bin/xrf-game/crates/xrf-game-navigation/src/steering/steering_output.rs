use xrf_game_contract::MovementHeading;
use xrf_math::glam::Vec3;

/// Velocity and heading of a creature's body for this tick, already within its speed and turning rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteeringOutput {
  /// Engine-space velocity along the ground in m/s.
  pub velocity: Vec3,
  /// Ground under a ledge the body steps off this tick; `None` while it walks or stands.
  pub landing: Option<Vec3>,
  /// Heading the body faces, which may differ from its way.
  pub heading: MovementHeading,
}
