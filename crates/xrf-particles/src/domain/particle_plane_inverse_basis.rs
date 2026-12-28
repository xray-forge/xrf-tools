use xrf_math::glam::Vec3;

/// Rows giving a point's coordinates along a rectangle's or triangle's `u` and `v` edges, the engine's `s1` and `s2`. A
/// point's offset from the corner dotted with each row is its coordinate along that edge, in edge lengths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ParticlePlaneInverseBasis {
  /// Row for the coordinate along `u`.
  pub s1: Vec3,
  /// Row for the coordinate along `v`.
  pub s2: Vec3,
}
