use xrf_math::glam::{Vec2, Vec3};

use crate::heightfield::walkable_heightfield::WalkableHeightfield;

/// Corner of a tile's polygons, at a corner of the cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TileVertex {
  /// Column and row in the level.
  pub(crate) column: u32,
  pub(crate) row: u32,
  /// Height in metres.
  pub(crate) height: f32,
}

impl TileVertex {
  /// Returns the vertex's place in the level.
  pub(crate) fn get_position(self, heightfield: &WalkableHeightfield) -> Vec3 {
    let corner: Vec2 = heightfield.get_corner();

    Vec3::new(
      corner.x + self.column as f32 * heightfield.get_cell_size(),
      self.height,
      corner.y + self.row as f32 * heightfield.get_cell_size(),
    )
  }
}
