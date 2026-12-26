use xrf_math::glam::{Vec3, Vec3A};

/// A ray as the engine's collision queries take it: from `origin` along `direction`, out to `range`.
///
/// Distances along it are in multiples of `direction`'s length, metres for a unit direction. Its vectors are SIMD
/// registers, as [`crate::Triangle`]'s corners are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
  pub origin: Vec3A,
  pub direction: Vec3A,
  pub range: f32,
}

impl Ray {
  pub fn new(origin: Vec3, direction: Vec3, range: f32) -> Self {
    Self {
      origin: Vec3A::from(origin),
      direction: Vec3A::from(direction),
      range,
    }
  }

  /// Returns whether a crossing at `distance` counts, ahead of the origin and not past the range, as in
  /// `CDB::COLLIDER`'s ray query.
  pub(crate) fn is_within(&self, distance: f32) -> bool {
    distance > 0.0 && distance <= self.range
  }
}
