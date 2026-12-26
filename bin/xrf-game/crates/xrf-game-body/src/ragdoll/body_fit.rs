use xrf_math::glam::Vec3;

/// Best placement of a creature whose motion pose must cover its fallen body, and the difference that remains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyFit {
  /// Position of the creature. Its height is that of the ground, the zero of the body.
  pub position: Vec3,
  /// Rotation about the vertical from facing `+z`, in radians, as the yaw of a heading.
  pub yaw: f32,
  /// Mean angle between the parts of the pose and the body, in radians. The get-up motion with the smallest value fits
  /// best.
  pub apart: f32,
}
