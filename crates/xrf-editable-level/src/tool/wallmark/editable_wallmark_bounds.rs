use xrf_math::{Aabb, Sphere};

/// Box and sphere of a decal, stored in [`crate::EditableWallmark`] as `bbox` and `bounds`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableWallmarkBounds {
  /// Box of the fan, grown by [`crate::EditableWallmark::BOX_GROWTH`].
  pub bbox: Aabb,
  /// Sphere around the fan's box before it grows.
  pub bounds: Sphere,
}
