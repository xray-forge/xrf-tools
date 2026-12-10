use xrf_math::Vector3d;

use crate::{LevelCformFace, LevelCformGeometry};

/// The collision form of a flat square floor at height zero, two upward-facing triangles a cell.
#[derive(Clone, Copy)]
pub struct LevelCollisionFixture {
  /// Cells a side.
  pub cells: u32,
  /// Metres a side of one cell.
  pub cell_size: f32,
  /// Both coordinates of the floor's lowest corner, in metres.
  pub origin: f32,
}

impl LevelCollisionFixture {
  /// The floor's vertices and faces, the faces' materials, flags and sectors varying as a shipped level's do.
  ///
  /// # Panics
  ///
  /// Never: every face names the floor's own vertices.
  pub fn render(&self) -> LevelCformGeometry {
    let side: u32 = self.cells + 1;
    let coordinate = |step: u32| step as f32 * self.cell_size + self.origin;
    let vertices: Vec<Vector3d> = (0..side * side)
      .map(|index| Vector3d::new(coordinate(index / side), 0.0, coordinate(index % side)))
      .collect();
    let faces: Vec<LevelCformFace> = (0..self.cells * self.cells)
      .flat_map(|cell| {
        let corner: u32 = cell / self.cells * side + cell % self.cells;

        [
          Self::render_face([corner, corner + 1, corner + side], cell * 2),
          Self::render_face([corner + side, corner + 1, corner + side + 1], cell * 2 + 1),
        ]
      })
      .collect();

    LevelCformGeometry::new(vertices, faces).expect("a floor names its own vertices")
  }

  fn render_face(vertices: [u32; 3], index: u32) -> LevelCformFace {
    LevelCformFace {
      vertices,
      material: (index % 40) as u16,
      is_shadow_suppressed: index.is_multiple_of(3),
      is_wallmark_suppressed: index.is_multiple_of(5),
      sector: (index % 300) as u16,
    }
  }
}
