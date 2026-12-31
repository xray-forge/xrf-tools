use xrf_math::glam::Vec3;

/// Place a projectile moved to in a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectileMotion {
  /// Engine space.
  pub position: Vec3,
  /// Facing as an object's angles, in radians.
  pub direction: Vec3,
}
