use xrf_math::glam::Vec3;

/// Ray against a creature's hit boxes, in engine space. It has a `start`, a unit `direction` and a `range`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyRay {
  pub start: Vec3,
  pub direction: Vec3,
  pub range: f32,
}
