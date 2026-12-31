use xrf_math::glam::{Mat4, Vec3};

/// Place of an anchor this frame, in renderer space.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AnchorPlace {
  /// True place in the world with the bone's rotation; for a first-person socket, its place at the eye carried into the
  /// world without the first-person lens.
  pub transform: Mat4,
  /// Place as the driving camera shows it, which for a first-person socket includes the first-person lens.
  pub shown: Vec3,
  /// Whether the anchor is a socket of a first-person object.
  pub is_first_person: bool,
}
