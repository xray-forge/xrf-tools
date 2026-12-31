use xrf_math::glam::Vec3;

/// Face of a body that a swept ball stops at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodySweepHit {
  /// Metres that the ball moves before it touches the body.
  pub distance: f32,
  /// Unit normal of the face, against the motion.
  pub normal: Vec3,
}
