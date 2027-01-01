/// Square of the light shadow atlas in texels: its corner and side.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ShadowTile {
  pub x: u32,
  pub y: u32,
  pub size: u32,
}

impl ShadowTile {
  /// Returns its region of the atlas in texels: x, y, width and height.
  pub(crate) fn get_region(self) -> [u32; 4] {
    [self.x, self.y, self.size, self.size]
  }
}
