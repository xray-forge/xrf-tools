use std::ops::RangeInclusive;

use xrf_collections::HashMap;
use xrf_geometry::PackGrid;
use xrf_math::{Aabb, EPS_L, Vector3d};

/// Welds points into vertices as `CDB::CollectorPacked` does for the collision forms.
///
/// A point takes the first vertex strictly within `EPS_L` on every axis among those [`PackGrid`] would file under its
/// cell of a grid over a box, or becomes a new one. A level's grid cells are tens of metres wide, so vertices are found
/// through a hash of small cells and then checked against the grid's filing, with the same result.
///
/// A point outside the box is clamped as in `VPack`: the cell index is unsigned, so a point below the box lands in the
/// last cell of that axis, not the first.
#[derive(Clone, Debug)]
pub(crate) struct GeometryCollector {
  vertices: Vec<Vector3d>,
  /// Last vertex packed in each small cell of [`Self::NEAR_CELL`].
  latest: HashMap<[i32; 3], u32>,
  /// Vertex packed before each one in its small cell.
  previous: Vec<Option<u32>>,
  minimum: Vector3d,
  size: Vector3d,
  reach: Vector3d,
}

impl GeometryCollector {
  /// Cells of the grid along each axis, past the first (`clpMX`, `clpMY`, `clpMZ`).
  pub(crate) const CELLS: [usize; 3] = [24, 16, 24];

  /// Width of a small cell in metres: far wider than `EPS_L`, so most points need one cell, and small enough to hold
  /// few vertices.
  const NEAR_CELL: f64 = 0.05;

  /// Distance in metres searched around a point, beyond `EPS_L` to allow for rounding.
  const NEAR_REACH: f64 = 2.0 * EPS_L as f64;

  /// Creates an empty collector over `bounds`.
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

  /// Returns the index of the vertex `point` packs into (`VPack`), adding it when new.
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

  /// Returns the packed vertices.
  pub(crate) fn into_vertices(self) -> Vec<Vector3d> {
    self.vertices
  }

  /// Returns the first packed vertex that `point` takes, or `None` when it needs a new one.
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

  /// Returns whether the grid files `vertex` under `cell`: on each axis its own cell, or the one a reach above it.
  fn is_filed(&self, vertex: &Vector3d, cell: [usize; 3]) -> bool {
    let home: [usize; 3] = self.get_cell(vertex);
    let above: [usize; 3] = self.get_cell(&(vertex + &self.reach));

    (0..3).all(|axis| cell[axis] == home[axis] || cell[axis] == above[axis])
  }

  /// Returns the small cells along an axis within [`Self::NEAR_REACH`] of `value`.
  fn get_near_cells(value: f32) -> RangeInclusive<i32> {
    let value: f64 = f64::from(value);

    Self::get_near_cell(value - Self::NEAR_REACH)..=Self::get_near_cell(value + Self::NEAR_REACH)
  }

  /// Returns the small cell along an axis that holds `value`.
  fn get_near_cell(value: f64) -> i32 {
    (value / Self::NEAR_CELL).floor() as i32
  }

  /// Returns the cell of `point`, `iFloor((p - min) / size * cells)` on each axis, clamped unsigned.
  fn get_cell(&self, point: &Vector3d) -> [usize; 3] {
    let axis = |value: f32, minimum: f32, size: f32, cells: usize| -> usize {
      let cell: f32 = ((value - minimum) / size * cells as f32).floor();

      // A negative index read as unsigned is past every cell, so it clamps to the last.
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
