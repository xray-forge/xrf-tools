use xrf_math::glam::Vec3;

/// A ray cast at a creature's hit boxes, in engine space: from `start` heading unit `direction`, `range` long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyRay {
  pub start: Vec3,
  pub direction: Vec3,
  pub range: f32,
}
