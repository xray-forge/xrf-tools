use xrf_math::Aabb;
use xrf_math::glam::Vec3;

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

  /// Returns the extent of the box `bounds` along the normalized `direction`.
  pub(crate) fn from_box(bounds: &Aabb, direction: Vec3) -> Self {
    let (min, max): (Vec3, Vec3) = (Vec3::from(bounds.min), Vec3::from(bounds.max));
    let along: f32 = ((min + max) * 0.5).dot(direction);
    let reach: f32 = ((max - min) * 0.5).dot(direction.abs());

    Self {
      nearest: along - reach,
      farthest: along + reach,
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
