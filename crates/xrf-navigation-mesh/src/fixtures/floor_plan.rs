use std::collections::BTreeSet;

use xrf_math::glam::Vec2;

use crate::{NavigationLinkKind, NavigationMesh, NavigationMeshBuilder, WalkableCell, WalkableHeightfield};

/// Level drawn cell by cell, each linked both ways to every neighbour within a step of its height.
#[derive(Clone, Debug)]
pub struct FloorPlan {
  corner: Vec2,
  cell_size: f32,
  /// Whether cells link down to a neighbour within a drop.
  has_drops: bool,
  cells: Vec<WalkableCell>,
  /// Two cells' places in `cells` with no link from the first to the second.
  walls: BTreeSet<(usize, usize)>,
  /// Links between cells no step joins.
  extra: BTreeSet<(usize, usize)>,
}

impl Default for FloorPlan {
  /// Creates a plan without a floor.
  fn default() -> Self {
    Self {
      corner: Self::CORNER,
      cell_size: Self::CELL_SIZE,
      has_drops: false,
      cells: Vec::new(),
      walls: BTreeSet::new(),
      extra: BTreeSet::new(),
    }
  }
}

impl FloorPlan {
  /// Side of a cell in metres unless [placed](Self::place) otherwise, X-Ray's own.
  pub const CELL_SIZE: f32 = 0.7;

  /// Corner unless [placed](Self::place) otherwise, off zero so that a mixed-up axis shows.
  pub const CORNER: Vec2 = Vec2::new(-20.0, 35.0);

  /// Creates a plan of one floor, its cells where `get_height` returns a height.
  pub fn new(columns: u32, rows: u32, get_height: impl Fn(u32, u32) -> Option<f32>) -> Self {
    let mut plan: Self = Self::default();

    plan.add_floor(columns, rows, get_height);

    plan
  }

  /// Puts the least x and z of the first cell at `corner`, and makes cells `cell_size` metres wide.
  pub fn place(self, corner: Vec2, cell_size: f32) -> Self {
    Self {
      corner,
      cell_size,
      ..self
    }
  }

  /// Links every cell one way to each neighbour further below than a step and within a drop.
  pub fn with_drops(self) -> Self {
    Self {
      has_drops: true,
      ..self
    }
  }

  /// Adds another floor.
  pub fn add_floor(&mut self, columns: u32, rows: u32, get_height: impl Fn(u32, u32) -> Option<f32>) {
    for row in 0..rows {
      for column in 0..columns {
        if let Some(height) = get_height(column, row) {
          self.cells.push(WalkableCell {
            column,
            row,
            height,
            links: [WalkableCell::NO_LINK; 4],
          });
        }
      }
    }
  }

  /// Unlinks two neighbouring cells, each a column and a row, both ways.
  ///
  /// # Panics
  ///
  /// Panics when there is no such cell, as does [`Self::add_link`].
  pub fn add_wall(&mut self, a: (u32, u32), b: (u32, u32)) {
    let (a, b) = (self.find(a), self.find(b));

    self.walls.extend([(a, b), (b, a)]);
  }

  /// Links one cell to its neighbour, whatever their heights.
  pub fn add_link(&mut self, from: (u32, u32), to: (u32, u32)) {
    self.extra.insert((self.find(from), self.find(to)));
  }

  /// Returns the level's cells, sorted and linked.
  ///
  /// # Panics
  ///
  /// Panics when the cells make no heightfield, or in [`Self::build`] no mesh.
  pub fn create_heightfield(&self) -> WalkableHeightfield {
    let mut order: Vec<usize> = (0..self.cells.len()).collect();

    order.sort_by_key(|cell| (self.cells[*cell].row, self.cells[*cell].column));

    let cells: Vec<WalkableCell> = order
      .iter()
      .map(|from| WalkableCell {
        links: std::array::from_fn(|direction| {
          let (columns, rows) = WalkableCell::DIRECTIONS[direction];
          let cell: &WalkableCell = &self.cells[*from];
          let beside = (
            cell.row.wrapping_add_signed(rows),
            cell.column.wrapping_add_signed(columns),
          );
          let first: usize = order.partition_point(|to| (self.cells[*to].row, self.cells[*to].column) < beside);
          let place = order[first..]
            .iter()
            .take_while(|to| (self.cells[**to].row, self.cells[**to].column) == beside)
            .position(|to| self.is_linked(*from, *to, direction));

          place.map_or(WalkableCell::NO_LINK, |place| (first + place) as u32)
        }),
        ..self.cells[*from]
      })
      .collect();

    WalkableHeightfield::new(self.corner, self.cell_size, cells).expect("the plan's cells")
  }

  /// Returns the level's cells and their mesh.
  pub fn build(&self) -> (WalkableHeightfield, NavigationMesh) {
    let heightfield: WalkableHeightfield = self.create_heightfield();
    let mesh: NavigationMesh = NavigationMeshBuilder::build(&heightfield).expect("the plan's mesh");

    (heightfield, mesh)
  }

  fn find(&self, (column, row): (u32, u32)) -> usize {
    self
      .cells
      .iter()
      .position(|cell| (cell.column, cell.row) == (column, row))
      .expect("a cell of the plan")
  }

  fn is_linked(&self, from: usize, to: usize, direction: usize) -> bool {
    let (a, b) = (&self.cells[from], &self.cells[to]);
    let (columns, rows) = WalkableCell::DIRECTIONS[direction];
    let is_neighbour: bool =
      a.column.checked_add_signed(columns) == Some(b.column) && a.row.checked_add_signed(rows) == Some(b.row);

    let drop: f32 = a.height - b.height;

    is_neighbour
      && !self.walls.contains(&(from, to))
      && (drop.abs() <= NavigationLinkKind::MAX_STEP
        || self.has_drops && (0.0..=NavigationLinkKind::MAX_DROP).contains(&drop)
        || self.extra.contains(&(from, to)))
  }
}
