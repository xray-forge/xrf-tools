use xrf_math::Aabb;
use xrf_math::glam::Vec3;

/// Nearest and farthest extent of a level along a normalized direction from the origin, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StaticDepthRange {
  pub nearest: f32,
  pub farthest: f32,
}

impl StaticDepthRange {
  /// Range of an empty level, the identity of [`Self::union`].
  const EMPTY: Self = Self {
    nearest: f32::INFINITY,
    farthest: f32::NEG_INFINITY,
  };

  /// Returns the extent of all `boxes` along the normalized `direction`, empty without any.
  pub(crate) fn from_boxes(boxes: &[Aabb], direction: Vec3) -> Self {
    boxes
      .iter()
      .map(|bounds| Self::from_box(bounds, direction))
      .fold(Self::EMPTY, Self::union)
  }

  /// Returns the extent of the box `bounds` along the normalized `direction`.
  fn from_box(bounds: &Aabb, direction: Vec3) -> Self {
    let (min, max): (Vec3, Vec3) = (Vec3::from(bounds.min), Vec3::from(bounds.max));
    let along: f32 = ((min + max) * 0.5).dot(direction);
    let reach: f32 = ((max - min) * 0.5).dot(direction.abs());

    Self {
      nearest: along - reach,
      farthest: along + reach,
    }
  }

  /// Returns the range covering both this and `other`.
  fn union(self, other: Self) -> Self {
    Self {
      nearest: self.nearest.min(other.nearest),
      farthest: self.farthest.max(other.farthest),
    }
  }
}
