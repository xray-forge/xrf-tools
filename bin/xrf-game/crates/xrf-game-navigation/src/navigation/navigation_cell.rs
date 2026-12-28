use xray_level::LevelAiGrid;

/// Cell of a level's navigation grid. Cells are grouped into square clusters, and no region spans two of them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NavigationCell {
  /// Index along x.
  pub(crate) column: u32,
  /// Index along z.
  pub(crate) row: u32,
}

impl NavigationCell {
  /// Cost of a step across an edge: a cell's side, in tenths of it.
  pub(crate) const STRAIGHT_COST: u32 = 10;

  /// Cost of a step past a corner: a cell's diagonal, in tenths of its side.
  pub(crate) const DIAGONAL_COST: u32 = 14;

  /// Number of cells along a cluster's side, 22 m on a shipped map.
  const CLUSTER_SIDE: u32 = 32;

  /// Number of cells in a cluster.
  pub(crate) const CLUSTER_CELLS: usize = (Self::CLUSTER_SIDE * Self::CLUSTER_SIDE) as usize;

  /// Returns the cell packed as `packed` in `grid`.
  pub(crate) fn unpack(grid: &LevelAiGrid, packed: u32) -> Self {
    let (column, row): (i64, i64) = grid.unpack_cell(packed);

    // Both are parts of a packed `u32`.
    Self {
      column: column as u32,
      row: row as u32,
    }
  }

  /// Returns the cost of the shortest walk to `other` over open cells, by straight and diagonal steps (octile
  /// distance).
  ///
  /// No walk there costs less, so a search that estimates by it finds the best one.
  pub(crate) fn get_cost_to(self, other: Self) -> u32 {
    let columns: u32 = self.column.abs_diff(other.column);
    let rows: u32 = self.row.abs_diff(other.row);
    let diagonal: u32 = columns.min(rows);

    Self::DIAGONAL_COST
      .saturating_mul(diagonal)
      .saturating_add(Self::STRAIGHT_COST.saturating_mul(columns.max(rows) - diagonal))
  }

  /// Returns whether the cell lies in the same cluster as `other`.
  pub(crate) fn is_in_cluster_of(self, other: Self) -> bool {
    self.column / Self::CLUSTER_SIDE == other.column / Self::CLUSTER_SIDE
      && self.row / Self::CLUSTER_SIDE == other.row / Self::CLUSTER_SIDE
  }

  /// Returns the cell's index within its cluster, below [`Self::CLUSTER_CELLS`].
  pub(crate) fn get_cluster_index(self) -> usize {
    (self.column % Self::CLUSTER_SIDE * Self::CLUSTER_SIDE + self.row % Self::CLUSTER_SIDE) as usize
  }
}
