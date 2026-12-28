use std::collections::BTreeSet;

use xrf_math::glam::{Vec2, Vec3};

use crate::{
  NavigationMesh, NavigationMeshBuilder, NavigationPolygon, NavigationPolygonId, NavigationPortal, WalkableCell,
  WalkableHeightfield,
};

/// Side of a cell in the tests' levels, X-Ray's own.
pub(crate) const CELL_SIZE: f32 = 0.7;
/// Corner of the tests' levels, off zero so that a mixed-up axis shows.
pub(crate) const CORNER: Vec2 = Vec2::new(-20.0, 35.0);

/// Level drawn cell by cell, each linked both ways to every neighbour within 1.5 m of its height.
#[derive(Default)]
pub(crate) struct FloorPlan {
  cells: Vec<WalkableCell>,
  /// Two cells' places in `cells` with no link from the first to the second.
  walls: BTreeSet<(usize, usize)>,
  /// Links between cells no step joins.
  extra: BTreeSet<(usize, usize)>,
}

impl FloorPlan {
  /// Creates a plan of one floor, its cells where `get_height` returns a height.
  pub(crate) fn new(columns: u32, rows: u32, get_height: impl Fn(u32, u32) -> Option<f32>) -> Self {
    let mut plan: Self = Self::default();

    plan.add_floor(columns, rows, get_height);

    plan
  }

  /// Adds another floor.
  pub(crate) fn add_floor(&mut self, columns: u32, rows: u32, get_height: impl Fn(u32, u32) -> Option<f32>) {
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

  /// Unlinks two neighbouring cells, both ways.
  pub(crate) fn add_wall(&mut self, a: (u32, u32), b: (u32, u32)) {
    let (a, b) = (self.find(a), self.find(b));

    self.walls.extend([(a, b), (b, a)]);
  }

  /// Links one cell to its neighbour, whatever their heights.
  pub(crate) fn add_link(&mut self, from: (u32, u32), to: (u32, u32)) {
    self.extra.insert((self.find(from), self.find(to)));
  }

  /// Returns the level's cells, sorted and linked.
  pub(crate) fn create_heightfield(&self) -> WalkableHeightfield {
    let mut order: Vec<usize> = (0..self.cells.len()).collect();

    order.sort_by_key(|cell| (self.cells[*cell].row, self.cells[*cell].column));

    let cells: Vec<WalkableCell> = order
      .iter()
      .map(|from| WalkableCell {
        links: std::array::from_fn(|direction| {
          let place = order.iter().position(|to| self.is_linked(*from, *to, direction));

          place.map_or(WalkableCell::NO_LINK, |place| place as u32)
        }),
        ..self.cells[*from]
      })
      .collect();

    WalkableHeightfield::new(CORNER, CELL_SIZE, cells).unwrap()
  }

  /// Returns the level's cells and their mesh.
  pub(crate) fn build(&self) -> (WalkableHeightfield, NavigationMesh) {
    let heightfield: WalkableHeightfield = self.create_heightfield();
    let mesh: NavigationMesh = NavigationMeshBuilder::build(&heightfield).unwrap();

    (heightfield, mesh)
  }

  fn find(&self, (column, row): (u32, u32)) -> usize {
    self
      .cells
      .iter()
      .position(|cell| (cell.column, cell.row) == (column, row))
      .unwrap()
  }

  fn is_linked(&self, from: usize, to: usize, direction: usize) -> bool {
    let (a, b) = (&self.cells[from], &self.cells[to]);
    let (columns, rows) = WalkableCell::DIRECTIONS[direction];
    let is_neighbour: bool =
      a.column.checked_add_signed(columns) == Some(b.column) && a.row.checked_add_signed(rows) == Some(b.row);

    is_neighbour
      && !self.walls.contains(&(from, to))
      && (self.extra.contains(&(from, to)) || (a.height - b.height).abs() <= 1.5)
  }
}

/// Questions tests ask of a mesh.
pub(crate) struct MeshProbe<'a> {
  pub(crate) heightfield: &'a WalkableHeightfield,
  pub(crate) mesh: &'a NavigationMesh,
}

impl MeshProbe<'_> {
  /// Returns the polygon under a cell's middle.
  pub(crate) fn find_polygon(&self, cell: usize) -> Option<NavigationPolygonId> {
    let middle: Vec3 = self.heightfield.get_middle(&self.heightfield.get_cells()[cell]);

    self.mesh.find_in_tile(middle, 0.0, 0.5)
  }

  /// Returns the cells no polygon lies under.
  pub(crate) fn get_uncovered(&self) -> Vec<(u32, u32)> {
    let cells: &[WalkableCell] = self.heightfield.get_cells();

    (0..cells.len())
      .filter(|cell| self.find_polygon(*cell).is_none())
      .map(|cell| (cells[cell].column, cells[cell].row))
      .collect()
  }

  /// Whether a straight walk between the middles of two cells stays on the mesh.
  pub(crate) fn is_open(&self, from: usize, to: usize) -> bool {
    let cells: &[WalkableCell] = self.heightfield.get_cells();
    let (Some(first), Some(last)) = (self.find_polygon(from), self.find_polygon(to)) else {
      return false;
    };
    let start: Vec3 = self.heightfield.get_middle(&cells[from]);
    let end: Vec3 = self.heightfield.get_middle(&cells[to]);
    let mut open: Vec<NavigationPolygonId> = vec![first];
    let mut seen: BTreeSet<NavigationPolygonId> = BTreeSet::from([first]);

    while let Some(id) = open.pop() {
      if id == last {
        return true;
      }

      for portal in self.mesh.get_polygon(id).get_portals() {
        if self.is_crossed(portal, start, end) && seen.insert(portal.polygon) {
          open.push(portal.polygon);
        }
      }
    }

    false
  }

  /// Returns the pairs of covered cells side by side a walk between which is open without a step, or shut with one.
  pub(crate) fn get_wrong_steps(&self) -> Vec<((u32, u32), (u32, u32))> {
    let cells: &[WalkableCell] = self.heightfield.get_cells();
    let mut wrong: Vec<((u32, u32), (u32, u32))> = vec![];

    for (from, cell) in cells.iter().enumerate() {
      for (direction, (columns, rows)) in WalkableCell::DIRECTIONS.into_iter().enumerate() {
        let is_beside = |other: &WalkableCell| {
          cell.column.checked_add_signed(columns) == Some(other.column)
            && cell.row.checked_add_signed(rows) == Some(other.row)
        };

        for (to, other) in cells.iter().enumerate().filter(|(_, other)| is_beside(other)) {
          let is_step: bool = self
            .heightfield
            .get_link(from as u32, direction)
            .is_some_and(|link| link as usize == to && (cell.height - other.height).abs() <= 1.5);

          if self.find_polygon(from).is_none() || self.find_polygon(to).is_none() {
            continue;
          }

          if self.is_open(from, to) != is_step {
            wrong.push(((cell.column, cell.row), (other.column, other.row)));
          }
        }
      }
    }

    wrong
  }

  /// Returns the number of parts of the mesh no portal joins.
  pub(crate) fn count_islands(&self) -> usize {
    let mut seen: BTreeSet<NavigationPolygonId> = BTreeSet::new();
    let mut islands: usize = 0;

    for id in self.mesh.get_polygon_ids() {
      let mut open: Vec<NavigationPolygonId> = vec![];

      if seen.insert(id) {
        islands += 1;
        open.push(id);
      }

      while let Some(id) = open.pop() {
        let neighbours = self
          .mesh
          .get_polygon(id)
          .get_portals()
          .iter()
          .map(|portal| portal.polygon);

        open.extend(neighbours.filter(|neighbour| seen.insert(*neighbour)));
      }
    }

    islands
  }

  /// Returns the area of the mesh seen from above, in cells.
  pub(crate) fn get_area(&self) -> f32 {
    let area: f32 = self
      .mesh
      .get_polygon_ids()
      .map(|id| Self::get_polygon_area(self.mesh.get_polygon(id)))
      .sum();

    area / (CELL_SIZE * CELL_SIZE)
  }

  /// Returns the area of a polygon seen from above, in square metres, above zero when it runs counter-clockwise.
  pub(crate) fn get_polygon_area(polygon: NavigationPolygon<'_>) -> f32 {
    let ends = polygon.get_corners().cycle().skip(1);

    polygon
      .get_corners()
      .zip(ends)
      .map(|(a, b)| (a.x * b.z - b.x * a.z) / 2.0)
      .sum()
  }

  /// Whether the walk from `start` to `end` passes between the portal's ends, those included.
  fn is_crossed(&self, portal: &NavigationPortal, start: Vec3, end: Vec3) -> bool {
    let flat = |point: Vec3| Vec2::new(point.x, point.z);
    let way: Vec2 = flat(end) - flat(start);
    let left: f32 = way.perp_dot(flat(self.mesh.get_vertex(portal.left)) - flat(start));
    let right: f32 = way.perp_dot(flat(self.mesh.get_vertex(portal.right)) - flat(start));

    left >= -1e-3 && right <= 1e-3
  }
}
