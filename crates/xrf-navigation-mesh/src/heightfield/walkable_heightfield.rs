use std::ops::Range;

use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Vec2, Vec3};

use crate::heightfield::walkable_cell::WalkableCell;
use crate::mesh::navigation_link_kind::NavigationLinkKind;

/// Walkable cells of a level, which a navigation mesh is built from. Recast calls it a compact heightfield.
///
/// Cells are sorted by row, then column. Several cells of one column are floors over each other, in any order.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkableHeightfield {
  corner: Vec2,
  cell_size: f32,
  columns: u32,
  rows: u32,
  cells: Vec<WalkableCell>,
  /// First cell of each row, and the number of cells last.
  row_starts: Vec<u32>,
}

impl WalkableHeightfield {
  /// Most columns and rows a level may have.
  pub const MAX_SIDE: u32 = 16_384;

  /// Creates a heightfield of `cells`. `corner` is the least x and z of the cell at column 0, row 0.
  ///
  /// # Errors
  ///
  /// Returns an error when the cells are out of order or past [`Self::MAX_SIDE`], a number is not finite, or a link
  /// leads to no cell of the neighbouring column.
  pub fn new(corner: Vec2, cell_size: f32, cells: Vec<WalkableCell>) -> XrfResult<Self> {
    XrfError::ensure(
      corner.is_finite() && cell_size.is_finite() && cell_size > 0.0,
      "Walkable cells need a finite corner and a size above zero",
    )?;
    XrfError::ensure(
      u32::try_from(cells.len()).is_ok_and(|count| count < WalkableCell::NO_LINK),
      "Too many walkable cells",
    )?;
    XrfError::ensure(
      cells.is_sorted_by_key(|cell| (cell.row, cell.column)),
      "Walkable cells are not sorted by row and column",
    )?;

    for (index, cell) in cells.iter().enumerate() {
      Self::check_cell(&cells, index, cell)?;
    }

    let columns: u32 = cells.iter().map(|cell| cell.column + 1).max().unwrap_or(0);
    let rows: u32 = cells.last().map_or(0, |cell| cell.row + 1);
    let row_starts: Vec<u32> = (0..=rows)
      .map(|row| cells.partition_point(|cell| cell.row < row) as u32)
      .collect();

    Ok(Self {
      corner,
      cell_size,
      columns,
      rows,
      cells,
      row_starts,
    })
  }

  /// Returns the least x and z of the cell at column 0, row 0.
  pub fn get_corner(&self) -> Vec2 {
    self.corner
  }

  /// Returns the length of a cell's side in metres.
  pub fn get_cell_size(&self) -> f32 {
    self.cell_size
  }

  /// Returns the number of columns.
  pub fn get_columns(&self) -> u32 {
    self.columns
  }

  /// Returns the number of rows.
  pub fn get_rows(&self) -> u32 {
    self.rows
  }

  /// Returns every cell, sorted by row, then column.
  pub fn get_cells(&self) -> &[WalkableCell] {
    &self.cells
  }

  /// Returns the ground at the middle of `cell`.
  pub fn get_middle(&self, cell: &WalkableCell) -> Vec3 {
    Vec3::new(
      self.corner.x + (cell.column as f32 + 0.5) * self.cell_size,
      cell.height,
      self.corner.y + (cell.row as f32 + 0.5) * self.cell_size,
    )
  }

  /// Returns the indices of the cells of `row` within `columns`.
  pub(crate) fn get_row(&self, row: u32, columns: Range<u32>) -> Range<u32> {
    let (Some(first), Some(last)) = (self.row_starts.get(row as usize), self.row_starts.get(row as usize + 1)) else {
      return 0..0;
    };
    let cells: &[WalkableCell] = &self.cells[*first as usize..*last as usize];

    first + cells.partition_point(|cell| cell.column < columns.start) as u32
      ..first + cells.partition_point(|cell| cell.column < columns.end) as u32
  }

  /// Returns the cell linked to `cell` in `direction`.
  pub(crate) fn get_link(&self, cell: u32, direction: usize) -> Option<u32> {
    Some(self.cells[cell as usize].links[direction]).filter(|to| *to != WalkableCell::NO_LINK)
  }

  /// Returns the cell a plain step from `cell` in `direction` leads to.
  pub(crate) fn get_step(&self, cell: u32, direction: usize) -> Option<u32> {
    self
      .get_link(cell, direction)
      .filter(|to| self.get_link_kind(cell, *to, direction).is_none())
  }

  /// Returns the kind of the link in `direction` from `cell` to `to`, `None` for a plain step.
  pub(crate) fn get_link_kind(&self, cell: u32, to: u32, direction: usize) -> Option<NavigationLinkKind> {
    let rise: f32 = self.cells[to as usize].height - self.cells[cell as usize].height;
    let is_two_way: bool = self.get_link(to, (direction + 2) % WalkableCell::DIRECTIONS.len()) == Some(cell);

    NavigationLinkKind::of_rise(rise, is_two_way)
  }

  /// Returns an error unless `cell` is within the largest level and its links lead to neighbours.
  fn check_cell(cells: &[WalkableCell], index: usize, cell: &WalkableCell) -> XrfResult {
    if cell.column >= Self::MAX_SIDE || cell.row >= Self::MAX_SIDE || !cell.height.is_finite() {
      return Err(XrfError::invalid(format!(
        "Walkable cell {index} at column {}, row {}, height {} is outside any level",
        cell.column, cell.row, cell.height
      )));
    }

    for (link, (column, row)) in cell.links.iter().zip(WalkableCell::DIRECTIONS) {
      if *link == WalkableCell::NO_LINK {
        continue;
      }

      let is_neighbour: bool = cells.get(*link as usize).is_some_and(|to| {
        cell.column.checked_add_signed(column) == Some(to.column) && cell.row.checked_add_signed(row) == Some(to.row)
      });

      if !is_neighbour {
        return Err(XrfError::invalid(format!(
          "Walkable cell {index} links to {link}, which is not beside it"
        )));
      }
    }

    Ok(())
  }
}
