use offset_allocator::Allocation;

/// Range of a span buffer's elements, held until freed. It is not `Copy`, so it is freed once.
pub struct Span {
  /// First element in the buffer.
  pub(crate) offset: u32,
  /// Requested element count; the allocator may reserve a few more.
  pub(crate) count: u32,
  pub(crate) region: u32,
  pub(crate) allocation: Allocation,
}

impl Span {
  /// Returns the first element's index in the buffer, for a shader to index from.
  pub fn get_offset(&self) -> u32 {
    self.offset
  }

  pub fn get_count(&self) -> u32 {
    self.count
  }
}

impl std::fmt::Debug for Span {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Span")
      .field("offset", &self.offset)
      .field("count", &self.count)
      .field("region", &self.region)
      .finish()
  }
}
