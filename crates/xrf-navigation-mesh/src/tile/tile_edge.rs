/// Far side of a polygon's edge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum TileEdge {
  /// Nothing a step leads to.
  Wall,
  /// Polygon of the same tile.
  Polygon(u32),
  /// Next tile, whose polygons are known once both are built.
  Seam {
    /// Cells of the level along this side of the edge, from its lesser column or row on. `None` where it has none.
    cells: Vec<Option<u32>>,
  },
}
