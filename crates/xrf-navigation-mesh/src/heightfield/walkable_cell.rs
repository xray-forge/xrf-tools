/// Ground of one square cell, and the cells beside it a creature can get to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkableCell {
  pub column: u32,
  pub row: u32,
  /// Height of the ground at the cell's middle, in metres.
  pub height: f32,
  /// Index of the cell linked in each of [`Self::DIRECTIONS`], or [`Self::NO_LINK`].
  pub links: [u32; 4],
}

impl WalkableCell {
  /// Link of a side that leads nowhere.
  pub const NO_LINK: u32 = u32::MAX;

  /// Columns and rows from a cell to its neighbour in each direction. Direction `(d + 2) % 4` leads back.
  pub const DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
}
