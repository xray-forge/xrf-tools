/// Two sections whose inventory icon rectangles cover a common cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquipmentGridOverlap {
  pub first: String,
  pub second: String,
  /// Top left cell of the overlap.
  pub cell: (u32, u32),
  pub overlapping_cells: u32,
}
