/// Range of an attribute's current value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeRange {
  pub min: f32,
  pub max: f32,
}

impl AttributeRange {
  /// Share from 0 to 1.
  pub const SHARE: Self = Self { min: 0.0, max: 1.0 };

  /// Rate or factor that no modifier may make negative.
  pub const NON_NEGATIVE: Self = Self {
    min: 0.0,
    max: f32::MAX,
  };

  /// Any value.
  pub const ANY: Self = Self {
    min: f32::MIN,
    max: f32::MAX,
  };

  /// Returns `value` limited to the range.
  pub fn clamp(self, value: f32) -> f32 {
    value.clamp(self.min, self.max)
  }
}
