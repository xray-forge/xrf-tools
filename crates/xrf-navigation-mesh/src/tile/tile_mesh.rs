use crate::tile::tile_polygon::TilePolygon;
use crate::tile::tile_vertex::TileVertex;

/// Polygons of one tile, not yet joined with its neighbours.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TileMesh {
  pub(crate) vertices: Vec<TileVertex>,
  pub(crate) polygons: Vec<TilePolygon>,
}
