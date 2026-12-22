use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// A creature's fall between steps, from the launch that began it until it walks on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Archived)]
pub(crate) struct FallState {
  /// Where it stood on the AI map as it left it, and stands again where the fall has no end: out of the level, or
  /// offline.
  pub(crate) left: Vec3,
  /// Seconds it still stands on what it landed on before it hops down to the map; zero in the air.
  pub(crate) perch: f32,
  /// Hops it made to get back to the map.
  pub(crate) hops: u32,
}

impl FallState {
  /// Begins the fall of a creature that stood at `left`.
  pub(crate) fn begin(left: Vec3) -> Self {
    Self {
      left,
      ..Self::default()
    }
  }
}
