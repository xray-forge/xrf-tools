use xrf_math::Vector3d;

/// Decoded `D3DCOLOR`-packed direction of a vertex and the extra byte in its alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelVertexDirection {
  /// Direction, each component in `-1..=1`.
  pub direction: Vector3d,
  /// Alpha byte: a normal's hemisphere term, or the low byte of a base coordinate for a tangent or binormal.
  pub extra: u8,
}
