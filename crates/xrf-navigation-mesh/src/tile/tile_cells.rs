use std::ops::Range;

use xrf_error::{XrfError, XrfResult};

use crate::heightfield::walkable_cell::WalkableCell;
use crate::heightfield::walkable_heightfield::WalkableHeightfield;

/// Cells of one square tile and of a border around it, with the links a plain step crosses.
///
/// Columns and rows count from the border's corner. The border shows the tile's outlines where its neighbours go on.
pub(crate) struct TileCells {
  /// First cell of each column, row by row, and the number of cells last.
  column_starts: Vec<u32>,
  /// Place of each cell among the level's.
  indices: Vec<u32>,
  places: Vec<(u32, u32)>,
  heights: Vec<f32>,
  links: Vec<[Option<u32>; 4]>,
}

impl TileCells {
  /// Columns and rows of a tile without its border.
  pub(crate) const TILE_SIDE: u32 = 32;
  /// Columns and rows of the border on each side.
  pub(crate) const BORDER: u32 = 4;
  /// Columns and rows with the border.
  pub(crate) const SIDE: u32 = Self::TILE_SIDE + 2 * Self::BORDER;

  /// Most floors over each other: a link to one is packed in six bits, of which one value means none.
  const MAX_FLOORS: u32 = 63;

  /// Takes the cells of the tile at `column` and `row` of the tiles.
  ///
  /// # Errors
  ///
  /// Returns an error when more than [`Self::MAX_FLOORS`] cells lie over each other.
  pub(crate) fn new(heightfield: &WalkableHeightfield, column: u32, row: u32) -> XrfResult<Self> {
    let cells: &[WalkableCell] = heightfield.get_cells();
    let first_column: i64 = i64::from(column * Self::TILE_SIDE) - i64::from(Self::BORDER);
    let first_row: i64 = i64::from(row * Self::TILE_SIDE) - i64::from(Self::BORDER);
    let columns: Range<u32> = first_column.max(0) as u32..(first_column + i64::from(Self::SIDE)) as u32;
    let mut count: u32 = 0;
    // Cells of a row follow each other in the level, so each row needs only its range and its first place here.
    let rows: Vec<(Range<u32>, u32)> = (0..Self::SIDE)
      .map(|row| {
        let range: Range<u32> =
          u32::try_from(first_row + i64::from(row)).map_or(0..0, |row| heightfield.get_row(row, columns.clone()));
        let first: u32 = count;

        count += range.len() as u32;

        (range, first)
      })
      .collect();
    let mut tile: Self = Self {
      column_starts: Vec::with_capacity((Self::SIDE * Self::SIDE + 1) as usize),
      indices: Vec::with_capacity(count as usize),
      places: Vec::with_capacity(count as usize),
      heights: Vec::with_capacity(count as usize),
      links: Vec::with_capacity(count as usize),
    };

    for (row, (range, _)) in (0..).zip(&rows) {
      let mut next: u32 = range.start;

      for column in 0..Self::SIDE {
        let first: u32 = tile.places.len() as u32;

        tile.column_starts.push(first);

        while next < range.end && i64::from(cells[next as usize].column) == first_column + i64::from(column) {
          tile.indices.push(next);
          tile.places.push((column, row));
          tile.heights.push(cells[next as usize].height);
          tile.links.push(std::array::from_fn(|direction| {
            let to: u32 = heightfield.get_step(next, direction)?;
            let neighbour: u32 = u32::checked_add_signed(row, WalkableCell::DIRECTIONS[direction].1)?;
            let (range, first) = rows.get(neighbour as usize)?;

            range.contains(&to).then(|| to - range.start + first)
          }));
          next += 1;
        }

        if tile.places.len() as u32 - first > Self::MAX_FLOORS {
          return Err(XrfError::invalid(format!(
            "More than {} walkable cells lie over each other at column {}, row {}",
            Self::MAX_FLOORS,
            first_column + i64::from(column),
            first_row + i64::from(row)
          )));
        }
      }
    }

    tile.column_starts.push(tile.places.len() as u32);

    Ok(tile)
  }

  /// Returns the number of cells, those of the border included.
  pub(crate) fn get_count(&self) -> usize {
    self.places.len()
  }

  /// Returns the cells at a column and row.
  pub(crate) fn get_column(&self, column: u32, row: u32) -> Range<usize> {
    let index: usize = (row * Self::SIDE + column) as usize;

    self.column_starts[index] as usize..self.column_starts[index + 1] as usize
  }

  /// Returns a cell's place among the level's.
  pub(crate) fn get_index(&self, cell: usize) -> u32 {
    self.indices[cell]
  }

  /// Returns the column and row of a cell.
  pub(crate) fn get_place(&self, cell: usize) -> (u32, u32) {
    self.places[cell]
  }

  /// Returns the ground's height at a cell in metres.
  pub(crate) fn get_height(&self, cell: usize) -> f32 {
    self.heights[cell]
  }

  /// Returns the cell a plain step leads to.
  pub(crate) fn get_link(&self, cell: usize, direction: usize) -> Option<usize> {
    self.links[cell][direction].map(|to| to as usize)
  }

  /// Whether a cell is of the tile, not of its border.
  pub(crate) fn is_inside(&self, cell: usize) -> bool {
    let inside: Range<u32> = Self::BORDER..Self::BORDER + Self::TILE_SIDE;
    let (column, row) = self.places[cell];

    inside.contains(&column) && inside.contains(&row)
  }
}
