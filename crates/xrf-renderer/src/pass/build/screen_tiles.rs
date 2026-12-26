/// Square tiles of a target as a list made on the GPU holds them (`common/screen_tiles`).
pub(crate) struct ScreenTiles;

impl ScreenTiles {
  /// Vertices of a tile's quad: two triangles.
  pub(crate) const QUAD_VERTICES: u32 = 6;

  /// Returns how many tiles of `tile` pixels a side cover a target.
  pub(crate) fn count((width, height): (u32, u32), tile: u32) -> u32 {
    width.div_ceil(tile) * height.div_ceil(tile)
  }
}
