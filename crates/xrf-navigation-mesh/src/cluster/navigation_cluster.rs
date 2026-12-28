use xrf_math::glam::Vec2;

/// Polygons of one tile joined by portals inside it (HPA*'s cluster): a walk in it leads from any to any other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NavigationCluster {
  /// Middle of its ground, an x and z that need not lie on it.
  pub(crate) centre: Vec2,
  pub(crate) tile: u32,
}
