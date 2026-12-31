use xrf_math::glam::Vec3;

/// Way an object leaves the hand that drops it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RigidBodyToss {
  /// Metres a second.
  pub velocity: Vec3,
  /// Radians a second.
  pub spin: Vec3,
  /// Feet of who drops it, or the object's own place without anyone. It lies there if it has nowhere else to.
  pub origin: Vec3,
}
