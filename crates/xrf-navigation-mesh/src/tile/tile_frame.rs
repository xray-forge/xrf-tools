use xrf_error::XrfError;
use xrf_math::glam::{Vec2, Vec3};

use crate::heightfield::walkable_heightfield::WalkableHeightfield;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_vertex::TileVertex;

/// Place of a tile in its level.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TileFrame<'a> {
  pub(crate) heightfield: &'a WalkableHeightfield,
  /// Column and row among the tiles.
  pub(crate) column: u32,
  pub(crate) row: u32,
  /// Height of the level's lowest cell in metres.
  pub(crate) lowest: f32,
}

impl TileFrame<'_> {
  /// Creates the vertex at a corner of the tile's cells.
  pub(crate) fn create_vertex(&self, (column, row): (u16, u16), height: f32) -> TileVertex {
    TileVertex {
      column: self.column * TileCells::TILE_SIDE + u32::from(column),
      row: self.row * TileCells::TILE_SIDE + u32::from(row),
      height,
    }
  }

  /// Returns the point of the level at `offset` metres of x and z from the tile's corner.
  pub(crate) fn get_position(&self, offset: Vec2, height: f32) -> Vec3 {
    let size: f32 = TileCells::TILE_SIDE as f32 * self.heightfield.get_cell_size();
    let corner: Vec2 = self.heightfield.get_corner();

    Vec3::new(
      corner.x + self.column as f32 * size + offset.x,
      height,
      corner.y + self.row as f32 * size + offset.y,
    )
  }

  /// Creates the error of a tile that does not build.
  pub(crate) fn create_error(&self, message: &str) -> XrfError {
    XrfError::invalid(format!(
      "The navigation tile at column {}, row {} does not build: {message}",
      self.column, self.row
    ))
  }
}
