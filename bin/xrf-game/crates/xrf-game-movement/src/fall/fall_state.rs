use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Fall of a creature between steps, from its launch until it walks on.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub(crate) struct FallState {
  /// Place on the mesh the creature left. It returns there when it falls out of the level or goes offline.
  pub(crate) left: Vec3,
  /// Seconds left to stand on what it landed on before it hops down to the mesh; zero in the air.
  pub(crate) perch: f32,
  /// Number of hops made to get back to the mesh.
  pub(crate) hops: u32,
}

impl FallState {
  /// Creates the fall of a creature that stood at `left`.
  pub(crate) fn begin(left: Vec3) -> Self {
    Self {
      left,
      ..Self::default()
    }
  }
}
