use rerecast::{DetailNavmesh, PolygonNavmesh};

use crate::recast::outline_sides::OutlineSides;

/// What Recast makes of a tile.
pub(crate) struct RecastMesh {
  pub(crate) polygons: PolygonNavmesh,
  /// Height triangles of each polygon.
  pub(crate) heights: DetailNavmesh,
  /// Sides of the outlines the polygons were cut from.
  pub(crate) sides: OutlineSides,
}
