use xrf_geometry::Ray;
use xrf_math::glam::Vec3;

/// Rays of a plan that are made and traced together.
#[derive(Clone, Debug)]
pub(crate) enum RayGroup {
  /// Packet of a directional light: a ray toward `toward` for `range` from each point marked in `facing`.
  ///
  /// Each ray starts `lift` along its direction from the point's origin. Rays are numbered from `first` in point order.
  Directional {
    toward: Vec3,
    lift: f32,
    range: f32,
    facing: [u32; Self::FACING_WORDS],
    first: u32,
  },
  /// One ray toward a positioned light, numbered `index`.
  Single { ray: Ray, index: u32 },
}

impl RayGroup {
  /// Words of a packet's point bits, enough for a detail slot's 225 points.
  pub(crate) const FACING_WORDS: usize = 8;

  /// Returns whether `facing` marks point `point`.
  pub(crate) fn is_facing(facing: &[u32; Self::FACING_WORDS], point: usize) -> bool {
    facing[point / 32] & (1 << (point % 32)) != 0
  }

  /// Returns whether the group is a packet rather than a single ray.
  pub(crate) fn is_packet(&self) -> bool {
    matches!(self, Self::Directional { .. })
  }
}
