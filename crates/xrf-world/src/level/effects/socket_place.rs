use xrf_math::glam::{Mat4, Vec3};

/// Place of a socket this frame, in renderer space.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SocketPlace {
  /// True place in the world with the bone's rotation; for a first-person socket, its place at the eye carried into the
  /// world without the first-person lens.
  pub transform: Mat4,
  /// Place as the driving camera shows it, which for a first-person socket includes the first-person lens.
  pub shown: Vec3,
  /// Whether the socket's object is first-person.
  pub is_first_person: bool,
}
