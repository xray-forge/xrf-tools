use xrf_math::glam::Vec3;

use crate::tile::tile_edge::TileEdge;

/// Polygon of one tile.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TilePolygon {
  /// Vertices of the tile, counter-clockwise with columns to the right and rows up.
  pub(crate) corners: Vec<u32>,
  /// Far side of the edge from each corner to the next.
  pub(crate) edges: Vec<TileEdge>,
  pub(crate) height_vertices: Vec<Vec3>,
  pub(crate) height_triangles: Vec<[u8; 3]>,
}
