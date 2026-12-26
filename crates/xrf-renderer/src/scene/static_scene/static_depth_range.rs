use xrf_math::glam::{Vec3, Vec4};

/// Nearest and farthest extent of a level's sectors along a normalized direction from the origin, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StaticDepthRange {
  pub nearest: f32,
  pub farthest: f32,
}

impl StaticDepthRange {
  /// Range of a level without sectors, the identity of [`Self::union`].
  pub(crate) const EMPTY: Self = Self {
    nearest: f32::INFINITY,
    farthest: f32::NEG_INFINITY,
  };

  /// Returns the extent of a bounding `sphere` along the normalized `direction`.
  pub(crate) fn from_sphere(sphere: Vec4, direction: Vec3) -> Self {
    let along: f32 = sphere.truncate().dot(direction);

    Self {
      nearest: along - sphere.w,
      farthest: along + sphere.w,
    }
  }

  /// Returns the range covering both this and `other`.
  pub(crate) fn union(self, other: Self) -> Self {
    Self {
      nearest: self.nearest.min(other.nearest),
      farthest: self.farthest.max(other.farthest),
    }
  }
}
