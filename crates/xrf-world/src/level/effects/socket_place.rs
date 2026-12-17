use xrf_math::glam::{Mat4, Vec3};

/// Where a socket stands in renderer space this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SocketPlace {
  /// Its true place in the world, turned as its bone: a first-person one's in the eye carried into the world, the
  /// first-person lens left out.
  pub transform: Mat4,
  /// Where the driving camera shows it: its true place, or a first-person one's as the first-person lens magnifies it.
  pub shown: Vec3,
  /// Whether its object is first-person.
  pub is_first_person: bool,
}
