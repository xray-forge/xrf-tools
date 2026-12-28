/// Straight side of a region's outline.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct OutlineSide {
  region: u16,
  /// Ends in columns and rows of the tile, the lesser first.
  low: (u16, u16),
  high: (u16, u16),
}

impl OutlineSide {
  /// Creates the side of `region` between two corners, in either order.
  pub(crate) fn new(region: u16, start: (u16, u16), end: (u16, u16)) -> Self {
    Self {
      region,
      low: start.min(end),
      high: start.max(end),
    }
  }

  /// Returns the region the side belongs to.
  pub(crate) fn get_region(self) -> u16 {
    self.region
  }

  /// Returns the ends in columns and rows of the tile, the lesser first.
  pub(crate) fn get_ends(self) -> ((u16, u16), (u16, u16)) {
    (self.low, self.high)
  }

  /// Returns the same side as seen from `region`.
  pub(crate) fn with_region(self, region: u16) -> Self {
    Self { region, ..self }
  }
}
