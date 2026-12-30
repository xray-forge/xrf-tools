/// Least and greatest turn of a joint about one axis, in radians. A joint with both at zero does not turn about it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JointLimit {
  pub minimum: f32,
  pub maximum: f32,
}
