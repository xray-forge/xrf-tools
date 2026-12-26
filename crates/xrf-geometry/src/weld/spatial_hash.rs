use xrf_collections::HashMap;
use xrf_math::Vector3d;

use crate::weld::spatial_hash_point::SpatialHashPoint;

/// Points numbered in the order they are added and hashed by cell, for finding the first one near a position. The
/// result is that of a scan over every point; the caller compares the points themselves.
#[derive(Clone, Debug)]
pub struct SpatialHash {
  /// Last point added to each cell.
  cells: HashMap<[i32; 3], u32>,
  points: Vec<SpatialHashPoint>,
  reach: f64,
}

impl SpatialHash {
  /// Width of a cell in search reaches: wide enough that most searches look in one cell, narrow enough that a cell
  /// holds few points.
  const CELL_REACHES: f64 = 64.0;

  /// Factor on the reach of a search, for the rounding of single precision.
  const MARGIN: f64 = 1.01;

  /// Creates an empty hash, searched within `reach` of a position along each axis.
  pub fn new(reach: f32) -> Self {
    Self {
      cells: HashMap::default(),
      points: Vec::new(),
      reach: f64::from(reach),
    }
  }

  /// Adds a point at `position`, numbered by how many were added before it.
  pub fn push(&mut self, position: &Vector3d) {
    let cell: [i32; 3] = self.get_cell(position, 0.0);
    let index: u32 = self.points.len() as u32;

    self.points.push(SpatialHashPoint {
      cell,
      previous: self.cells.insert(cell, index),
    });
  }

  /// Removes the points added after the first `count`.
  pub fn truncate(&mut self, count: usize) {
    while self.points.len() > count
      && let Some(SpatialHashPoint { cell, previous }) = self.points.pop()
    {
      match previous {
        Some(previous) => self.cells.insert(cell, previous),
        None => self.cells.remove(&cell),
      };
    }
  }

  /// Returns the lowest numbered point near `position` that `is_match` accepts. `is_match` must measure the distance
  /// itself, as it is also given points past the reach.
  pub fn find_first(&self, position: &Vector3d, is_match: impl Fn(u32) -> bool) -> Option<u32> {
    let reach: f64 = self.reach * Self::MARGIN;
    let low: [i32; 3] = self.get_cell(position, -reach);
    let high: [i32; 3] = self.get_cell(position, reach);
    let mut first: Option<u32> = None;

    for x in low[0]..=high[0] {
      for y in low[1]..=high[1] {
        for z in low[2]..=high[2] {
          let mut next: Option<u32> = self.cells.get(&[x, y, z]).copied();

          while let Some(point) = next {
            if first.is_none_or(|first| point < first) && is_match(point) {
              first = Some(point);
            }

            next = self.points[point as usize].previous;
          }
        }
      }
    }

    first
  }

  /// Returns the cell of the position `offset` from `position` along each axis.
  fn get_cell(&self, position: &Vector3d, offset: f64) -> [i32; 3] {
    position
      .to_array()
      .map(|value| ((f64::from(value) + offset) / (self.reach * Self::CELL_REACHES)).floor() as i32)
  }
}
