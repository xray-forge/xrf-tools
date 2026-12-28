use xrf_math::glam::Vec3;

use crate::fixtures::FloorPlan;
use crate::{NavigationLocation, NavigationMesh, NavigationPolygonId, WalkableCell, WalkableHeightfield};

/// Returns the place `column` and `row` cells from the corner of a [`FloorPlan`] not placed anywhere, at `height`.
pub(crate) fn at(column: f32, row: f32, height: f32) -> Vec3 {
  Vec3::new(
    FloorPlan::CORNER.x + column * FloorPlan::CELL_SIZE,
    height,
    FloorPlan::CORNER.y + row * FloorPlan::CELL_SIZE,
  )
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

    self.mesh.find_nearest_polygon(middle, 0.0, 0.5)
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
    let locate = |cell: usize| {
      Some(NavigationLocation {
        position: self.heightfield.get_middle(&cells[cell]),
        polygon: self.find_polygon(cell)?,
      })
    };

    locate(from)
      .zip(locate(to))
      .is_some_and(|(from, to)| self.mesh.is_way_clear(from, to.position))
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

  /// Returns the area of the mesh seen from above, in cells.
  pub(crate) fn get_area(&self) -> f32 {
    let area: f32 = self
      .mesh
      .get_polygon_ids()
      .map(|id| self.mesh.get_polygon(id).get_area())
      .sum();

    area / (FloorPlan::CELL_SIZE * FloorPlan::CELL_SIZE)
  }
}
