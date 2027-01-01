use std::f32::consts::PI;

/// Least and greatest turn of a joint about one axis, in radians. A joint with both at zero does not turn about it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JointLimit {
  pub minimum: f32,
  pub maximum: f32,
}

impl JointLimit {
  /// Limit of an axis that nothing holds.
  pub const FREE: Self = Self {
    minimum: -PI,
    maximum: PI,
  };

  /// Limit of an axis about which the joint does not turn.
  pub const LOCKED: Self = Self {
    minimum: 0.0,
    maximum: 0.0,
  };
}
