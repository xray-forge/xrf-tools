/// Size of a grass ring and its item lists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GrassBuildSize {
  /// Slots in the ring.
  pub cells: u32,
  /// Most tufts in a cell.
  pub per_cell: u32,
  /// Rings of cells around the camera's.
  pub bands: u32,
  /// Items in each list.
  pub capacity: u32,
}

impl GrassBuildSize {
  /// Bytes of a cached tuft or a planted item: two vectors.
  pub(crate) const ITEM_BYTES: u64 = 32;

  /// Returns the size for a reach and a slot's candidates, limited to one storage binding; tufts that do not fit are
  /// dropped. List capacity is a power of two, so dragging a setting rarely rebuilds them.
  pub(crate) fn wanted(reach: u32, candidates: u32, binding_limit: u64) -> Self {
    // Counted in 64 bits, since a wide reach at a dense spacing overflows 32 before the binding limit applies.
    let line: u64 = u64::from(reach) * 2 + 1;
    let cells: u64 = line.saturating_mul(line);
    let per_cell: u64 = u64::from(candidates).min(binding_limit / cells.max(1).saturating_mul(Self::ITEM_BYTES));
    let most: u64 = (binding_limit / Self::ITEM_BYTES).min(u64::from(u32::MAX));

    Self {
      cells: cells.min(u64::from(u32::MAX)) as u32,
      per_cell: per_cell.max(1) as u32,
      bands: reach.saturating_add(1),
      capacity: cells
        .saturating_mul(u64::from(candidates))
        .checked_next_power_of_two()
        .map_or(most, |capacity| capacity.clamp(1, most)) as u32,
    }
  }

  /// Returns whether this size holds `wanted` in at most twice its room, so memory is freed when a radius or density
  /// drops.
  pub(crate) fn is_fitting(&self, wanted: &Self) -> bool {
    let is_outgrown: bool = wanted.capacity > self.capacity
      || wanted.cells > self.cells
      || wanted.per_cell > self.per_cell
      || wanted.bands > self.bands;

    !is_outgrown && self.get_bytes() <= 2 * wanted.get_bytes()
  }

  /// Returns the size of the ring and lists in bytes.
  fn get_bytes(&self) -> u64 {
    u64::from(self.capacity) * (Self::ITEM_BYTES * 2 + 4)
      + u64::from(self.cells) * u64::from(self.per_cell) * Self::ITEM_BYTES
  }
}
