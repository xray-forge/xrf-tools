use xrf_math::glam::Vec2;

use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::path::leg_step::LegStep;

/// Place a leg's search reached.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LegNode {
  /// Step by which the creature gets here.
  pub(crate) step: LegStep,
  /// Position as x and z.
  pub(crate) place: Vec2,
  /// Polygon it goes on over.
  pub(crate) polygon: NavigationPolygonId,
}
