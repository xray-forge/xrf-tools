use xrf_math::glam::Vec2;

use crate::tile::tile_cells::TileCells;

/// Ground of a tile's regions: their cells, and the height between the cells' middles.
///
/// Recast gives a vertex the height of one cell beside it, so on a slope its ground is off by up to a cell's rise.
pub(crate) struct TileGround<'a> {
  pub(crate) cells: &'a TileCells,
  /// Region of each cell.
  regions: &'a [u16],
}

impl<'a> TileGround<'a> {
  /// Columns and rows from the first of four cells round a point to each, so that direction `(index + 1) % 4` of
  /// [`crate::WalkableCell::DIRECTIONS`] leads from each to the next.
  const SQUARE: [(u32, u32); 4] = [(0, 0), (0, 1), (1, 1), (1, 0)];

  /// Creates the ground of `cells`, whose regions are given for each.
  pub(crate) fn new(cells: &'a TileCells, regions: &'a [u16]) -> Self {
    Self { cells, regions }
  }

  /// Returns the place of a corner of the tile's cells, counted from the border's corner.
  pub(crate) fn get_corner((column, row): (u16, u16)) -> Vec2 {
    Vec2::new(f32::from(column), f32::from(row)) + TileCells::BORDER as f32
  }

  /// Returns a cell's place among the level's.
  pub(crate) fn get_index(&self, cell: usize) -> u32 {
    self.cells.get_index(cell)
  }

  /// Returns the cell a plain step leads to.
  pub(crate) fn get_link(&self, cell: usize, direction: usize) -> Option<usize> {
    self.cells.get_link(cell, direction)
  }

  /// Returns the region of a cell.
  pub(crate) fn get_region(&self, cell: usize) -> u16 {
    self.regions[cell]
  }

  /// Returns the cell of `region` at a column and row counted from the border's corner.
  pub(crate) fn find_cell(&self, region: u16, column: u32, row: u32) -> Option<usize> {
    self
      .cells
      .get_column(column, row)
      .find(|cell| self.regions[*cell] == region)
  }

  /// Returns the height at `place`, a column and row counted from the border's corner, on or beside `region`.
  ///
  /// It is drawn from the region's cells round the place and those a step from them, so two regions that meet agree.
  /// `None` when no cell of the region is round it.
  pub(crate) fn get_height(&self, region: u16, place: Vec2) -> Option<f32> {
    // The middles of the four cells round the place are the corners of a square.
    let first: Vec2 = (place - 0.5).floor();
    let part: Vec2 = place - 0.5 - first;
    let mut floors: [Option<usize>; 4] = Self::SQUARE.map(|(column, row)| {
      let (column, row): (u32, u32) = (first.x as u32 + column, first.y as u32 + row);

      if column >= TileCells::SIDE || row >= TileCells::SIDE {
        return None;
      }

      self.find_cell(region, column, row)
    });

    // Twice reaches the cell across the square from the only one of the region.
    for _ in 0..2 {
      for index in 0..4 {
        let (next, back): (usize, usize) = ((index + 1) % 4, (index + 3) % 4);

        floors[index] = floors[index]
          .or_else(|| floors[back].and_then(|cell| self.cells.get_link(cell, (back + 1) % 4)))
          .or_else(|| floors[next].and_then(|cell| self.cells.get_link(cell, (index + 3) % 4)));
      }
    }

    let mut height: f32 = 0.0;
    let mut total: f32 = 0.0;

    for (floor, (column, row)) in floors.iter().zip(Self::SQUARE) {
      let along_column: f32 = if column == 0 { 1.0 - part.x } else { part.x };
      let along_row: f32 = if row == 0 { 1.0 - part.y } else { part.y };

      if let Some(cell) = floor {
        height += self.cells.get_height(*cell) * along_column * along_row;
        total += along_column * along_row;
      }
    }

    (total > 0.0).then_some(height / total)
  }
}
