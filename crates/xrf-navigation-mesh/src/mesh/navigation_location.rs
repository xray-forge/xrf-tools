use xrf_math::glam::Vec3;

use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Point on the ground of a mesh, and its polygon (Unreal `FNavLocation`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationLocation {
  /// Place on the polygon's ground, or no more than a centimetre beside it.
  pub position: Vec3,
  pub polygon: NavigationPolygonId,
}
