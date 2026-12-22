use xrf_level::LevelAiGrid;

/// A cell of a level's navigation grid, and the square cluster of cells it lies in, which regions are kept within.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NavigationCell {
  /// Cells along x.
  pub(crate) column: u32,
  /// Cells along z.
  pub(crate) row: u32,
}

impl NavigationCell {
  /// What a step to the next cell across an edge costs: a cell's side, in tenths of it.
  pub(crate) const STRAIGHT_COST: u32 = 10;

  /// What a step past a corner costs: a cell's diagonal, in tenths of its side.
  pub(crate) const DIAGONAL_COST: u32 = 14;

  /// Cells along a cluster's side, 22 m of a shipped map's.
  const CLUSTER_SIDE: u32 = 32;

  /// Cells a cluster holds.
  pub(crate) const CLUSTER_CELLS: usize = (Self::CLUSTER_SIDE * Self::CLUSTER_SIDE) as usize;

  /// Returns the cell that `packed` stands for in `grid`.
  pub(crate) fn unpack(grid: &LevelAiGrid, packed: u32) -> Self {
    let (column, row): (i64, i64) = grid.unpack_cell(packed);

    // Both are parts of a packed `u32`.
    Self {
      column: column as u32,
      row: row as u32,
    }
  }

  /// Returns what the shortest walk to `other` over open cells costs, by straight and diagonal steps (the octile
  /// distance): never more than any walk there does, so a search that estimates by it finds the best.
  pub(crate) fn get_cost_to(self, other: Self) -> u32 {
    let columns: u32 = self.column.abs_diff(other.column);
    let rows: u32 = self.row.abs_diff(other.row);
    let diagonal: u32 = columns.min(rows);

    Self::DIAGONAL_COST
      .saturating_mul(diagonal)
      .saturating_add(Self::STRAIGHT_COST.saturating_mul(columns.max(rows) - diagonal))
  }

  /// Returns whether the cell lies in the cluster `other` does.
  pub(crate) fn is_in_cluster_of(self, other: Self) -> bool {
    self.column / Self::CLUSTER_SIDE == other.column / Self::CLUSTER_SIDE
      && self.row / Self::CLUSTER_SIDE == other.row / Self::CLUSTER_SIDE
  }

  /// Returns the cell's place among its cluster's, below [`Self::CLUSTER_CELLS`].
  pub(crate) fn get_cluster_index(self) -> usize {
    (self.column % Self::CLUSTER_SIDE * Self::CLUSTER_SIDE + self.row % Self::CLUSTER_SIDE) as usize
  }
}
