use serde::{Deserialize, Serialize};

/// Rotation, the engine's `Fquaternion`: the vector part `x`, `y`, `z`, then the scalar `w`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quaternion {
  pub x: f32,
  pub y: f32,
  pub z: f32,
  pub w: f32,
}

impl Quaternion {
  /// Quaternion of no rotation.
  pub const IDENTITY: Self = Self {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 1.0,
  };

  /// Returns the rotation at unit length, or the identity where the length is zero or not finite.
  pub fn normalize_or_identity(&self) -> Self {
    let length: f32 = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();

    if length == 0.0 || !length.is_finite() {
      return Self::IDENTITY;
    }

    Self {
      x: self.x / length,
      y: self.y / length,
      z: self.z / length,
      w: self.w / length,
    }
  }
}
