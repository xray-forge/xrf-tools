use crate::tile::tile_cells::TileCells;
use crate::tile::tile_vertex::TileVertex;

/// Side two neighbouring tiles share.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct SeamPlace {
  /// Whether the side runs along a row; otherwise it runs along a column.
  pub(crate) is_along_row: bool,
  /// Row or column of cells the side runs before.
  pub(crate) line: u32,
  /// Tile along the line.
  pub(crate) tile: u32,
}

impl SeamPlace {
  /// Returns the place of a polygon's edge on the side of its tile.
  pub(crate) fn of_edge(start: &TileVertex, end: &TileVertex) -> Self {
    let is_along_row: bool = start.row == end.row;
    let (line, along): (u32, u32) = if is_along_row {
      (start.row, start.column.min(end.column))
    } else {
      (start.column, start.row.min(end.row))
    };

    Self {
      is_along_row,
      line,
      tile: along / TileCells::TILE_SIDE,
    }
  }

  /// Returns the column or row of a vertex along the side.
  pub(crate) fn get_along(self, vertex: &TileVertex) -> u32 {
    if self.is_along_row { vertex.column } else { vertex.row }
  }

  /// Returns the direction of [`crate::WalkableCell::DIRECTIONS`] out of a polygon whose edge lies here, by whether the
  /// edge rises along the side.
  pub(crate) fn get_direction(self, is_rising: bool) -> usize {
    match (self.is_along_row, is_rising) {
      (true, true) => 3,
      (true, false) => 1,
      (false, true) => 2,
      (false, false) => 0,
    }
  }
}
