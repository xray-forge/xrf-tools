use serde::Serialize;

/// Bounds between which a drop draws its number of items, or of rounds for ammo.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DropCount {
  pub min: f32,
  pub max: f32,
}

impl DropCount {
  /// Returns the bounds times `multiplier`.
  pub(crate) fn scale(self, multiplier: f32) -> Self {
    Self {
      min: self.min * multiplier,
      max: self.max * multiplier,
    }
  }
}
