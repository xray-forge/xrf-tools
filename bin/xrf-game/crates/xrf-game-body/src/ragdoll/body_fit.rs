use xrf_math::glam::Vec3;

/// How a pose of a creature's motion lies over its fallen body: where the creature stands for the two to cover each
/// other best, and how far they still differ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyFit {
  /// Where the creature stands, beside the ground's height, which is the body's own zero.
  pub position: Vec3,
  /// Angle it turns by about the vertical from facing `+z`, in radians, as a heading's yaw.
  pub yaw: f32,
  /// Mean angle between the parts of the two, in radians: the least of several is the motion to rise by.
  pub apart: f32,
}
