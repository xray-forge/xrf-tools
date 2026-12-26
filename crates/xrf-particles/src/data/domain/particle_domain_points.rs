use serde::{Deserialize, Serialize};
use xrf_math::Vector3d;

/// Two vectors placing a domain, the engine's `pDomain::p1` and `p2`. The shape decides their meaning.
///
/// Serialized as a two-element array.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(from = "(Vector3d, Vector3d)", into = "(Vector3d, Vector3d)")]
pub struct ParticleDomainPoints {
  /// Corner, centre, start, or a point on the plane.
  pub p1: Vector3d,
  /// A box's far corner, the offset to a line's or axis's end, or a plane's normal.
  pub p2: Vector3d,
}

impl From<(Vector3d, Vector3d)> for ParticleDomainPoints {
  fn from((p1, p2): (Vector3d, Vector3d)) -> Self {
    Self { p1, p2 }
  }
}

impl From<ParticleDomainPoints> for (Vector3d, Vector3d) {
  fn from(points: ParticleDomainPoints) -> Self {
    (points.p1, points.p2)
  }
}
