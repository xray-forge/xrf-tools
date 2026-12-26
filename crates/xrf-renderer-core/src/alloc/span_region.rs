use offset_allocator::Allocator;

/// Region added by one growth of a span buffer: an allocator over the elements from `base`.
pub(crate) struct SpanRegion {
  pub allocator: Allocator,
  pub base: u32,
}
