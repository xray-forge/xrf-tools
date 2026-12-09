use xrf_math::{Aabb, Sphere};

/// The box and sphere `AddWallmark` gives a decal's fan, the values [`crate::EditableWallmark`] stores as its `bbox` and
/// `bounds`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableWallmarkBounds {
  /// The fan's box grown by [`crate::EditableWallmark::BOX_GROWTH`].
  pub bbox: Aabb,
  /// The sphere about the fan's box before it grows.
  pub bounds: Sphere,
}
