use xrf_math::glam::Vec2;

use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Straight walk over one polygon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PolygonCrossing {
  pub(crate) polygon: NavigationPolygonId,
  /// Start of the crossing, an x and z.
  pub(crate) from: Vec2,
  /// End of the crossing, an x and z.
  pub(crate) to: Vec2,
  /// Places in the mesh's list of the portals the creature comes and leaves by, where it does.
  pub(crate) portals: [Option<u32>; 2],
}
