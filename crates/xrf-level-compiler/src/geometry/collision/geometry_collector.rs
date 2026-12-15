use std::ops::RangeInclusive;

use xrf_collections::HashMap;
use xrf_geometry::PackGrid;
use xrf_math::{Aabb, EPS_L, Vector3d};

/// Points packed into vertices as `CDB::CollectorPacked` packs the collision forms: a point takes the first vertex
/// packed strictly within `EPS_L` on every axis among those [`PackGrid`] would file under the point's cell of a grid
/// over a box, or becomes one.
///
/// Over a level the grid's cells are tens of metres wide, too full to scan for each corner: a vertex is found through
/// the hash of the small cell it lies in, then held to the grid's filing. The vertex found is the same.
///
/// A point outside the box is clamped as `VPack` clamps it: the cell index is unsigned, so a point below the box lands
/// in the last cell of that axis, not the first.
#[derive(Clone, Debug)]
pub(crate) struct GeometryCollector {
  vertices: Vec<Vector3d>,
  /// The last vertex packed in each small cell, [`Self::NEAR_CELL`] wide, that holds any.
  latest: HashMap<[i32; 3], u32>,
  /// The vertex packed before each one in its small cell.
  previous: Vec<Option<u32>>,
  minimum: Vector3d,
  size: Vector3d,
  reach: Vector3d,
}

impl GeometryCollector {
  /// Cells of the grid along each axis, past the first (`clpMX`, `clpMY`, `clpMZ`).
  pub(crate) const CELLS: [usize; 3] = [24, 16, 24];

  /// The width of a small cell, in metres: far wider than `EPS_L`, so a point mostly looks in one, and narrow enough
  /// that one holds few vertices.
  const NEAR_CELL: f64 = 0.05;

  /// How far around a point small cells are looked in, in metres: past `EPS_L`, whatever the test's rounding.
  const NEAR_REACH: f64 = 2.0 * EPS_L as f64;

  /// A collector over `bounds`.
  pub(crate) fn new(bounds: &Aabb) -> Self {
    let size: Vector3d = &bounds.max - &bounds.min;

    Self {
      vertices: Vec::new(),
      latest: HashMap::new(),
      previous: Vec::new(),
      minimum: bounds.min,
      reach: PackGrid::new(Self::CELLS).get_reach(&size),
      size,
    }
  }

  /// The vertex `point` packs into, `VPack`.
  pub(crate) fn pack(&mut self, point: &Vector3d) -> u32 {
    if let Some(found) = self.find(point) {
      return found;
    }

    let index: u32 = self.vertices.len() as u32;

    self.vertices.push(*point);
    self.previous.push(self.latest.insert(
      [point.x, point.y, point.z].map(|value| Self::get_near_cell(f64::from(value))),
      index,
    ));

    index
  }

  /// The vertices packed, taken.
  pub(crate) fn into_vertices(self) -> Vec<Vector3d> {
    self.vertices
  }

  /// The first vertex packed that `point` takes, none where it becomes one.
  fn find(&self, point: &Vector3d) -> Option<u32> {
    let cell: [usize; 3] = self.get_cell(point);
    let [near_x, near_y, near_z] = [point.x, point.y, point.z].map(Self::get_near_cells);
    let mut found: Option<u32> = None;

    for x in near_x {
      for y in near_y.clone() {
        for z in near_z.clone() {
          let mut next: Option<u32> = self.latest.get(&[x, y, z]).copied();

          while let Some(index) = next {
            let vertex: &Vector3d = &self.vertices[index as usize];

            if found.is_none_or(|found| index < found) && vertex.similar(point, EPS_L) && self.is_filed(vertex, cell) {
              found = Some(index);
            }

            next = self.previous[index as usize];
          }
        }
      }
    }

    found
  }

  /// Whether the grid files `vertex` under `cell`: on each axis its own cell, or the one a reach above it.
  fn is_filed(&self, vertex: &Vector3d, cell: [usize; 3]) -> bool {
    let home: [usize; 3] = self.get_cell(vertex);
    let above: [usize; 3] = self.get_cell(&(vertex + &self.reach));

    (0..3).all(|axis| cell[axis] == home[axis] || cell[axis] == above[axis])
  }

  /// The small cells along an axis within [`Self::NEAR_REACH`] of `value`.
  fn get_near_cells(value: f32) -> RangeInclusive<i32> {
    let value: f64 = f64::from(value);

    Self::get_near_cell(value - Self::NEAR_REACH)..=Self::get_near_cell(value + Self::NEAR_REACH)
  }

  /// The small cell along an axis `value` lies in.
  fn get_near_cell(value: f64) -> i32 {
    (value / Self::NEAR_CELL).floor() as i32
  }

  /// The cell `point` falls in: `iFloor((p - min) / size * cells)` on each axis, clamped unsigned.
  fn get_cell(&self, point: &Vector3d) -> [usize; 3] {
    let axis = |value: f32, minimum: f32, size: f32, cells: usize| -> usize {
      let cell: f32 = ((value - minimum) / size * cells as f32).floor();

      // A negative index read as unsigned is past every cell, and clamps to the last.
      if cell < 0.0 || cell.is_nan() {
        cells
      } else {
        (cell as usize).min(cells)
      }
    };
    let [cells_x, cells_y, cells_z] = Self::CELLS;

    [
      axis(point.x, self.minimum.x, self.size.x, cells_x),
      axis(point.y, self.minimum.y, self.size.y, cells_y),
      axis(point.z, self.minimum.z, self.size.z, cells_z),
    ]
  }
}
