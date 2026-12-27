use offset_allocator::{Allocation, Allocator};

use crate::alloc::span::Span;
use crate::alloc::span_region::SpanRegion;

/// Allocates ranges of a growable run of elements, without touching the GPU.
///
/// Each growth adds a region with its own `offset-allocator`, which is O(1) but cannot grow in place, so a held range
/// keeps its offset.
pub struct SpanAllocator {
  regions: Vec<SpanRegion>,
  capacity: u32,
}

impl SpanAllocator {
  /// Spans a region can always hold, if it has the elements for them, however scattered they are.
  ///
  /// Each region's node table is allocated in full for this count, so it bounds a region's cost. Past it a region
  /// refuses requests as if it were full, and the next growth adds room for as many again.
  pub const REGION_SPANS: u32 = 2048;

  /// Nodes the allocator keeps spare; it refuses a request once fewer are left.
  const SPARE_NODES: u32 = 2;

  pub fn new(capacity: u32) -> Self {
    let mut allocator: Self = Self {
      regions: Vec::new(),
      capacity: 0,
    };

    allocator.grow(capacity.max(1));
    allocator
  }

  /// Returns the number of elements covered, held or free.
  pub fn get_capacity(&self) -> u32 {
    self.capacity
  }

  /// Returns the number of free elements over every region, however scattered.
  pub fn get_free(&self) -> u32 {
    self
      .regions
      .iter()
      .map(|region| region.allocator.storage_report().total_free_space)
      .sum()
  }

  /// Allocates `count` elements from the first region with room, or returns `None` when none has.
  pub fn allocate(&mut self, count: u32) -> Option<Span> {
    let count: u32 = count.max(1);

    self.regions.iter_mut().enumerate().find_map(|(index, region)| {
      let allocation: Allocation = region.allocator.allocate(count)?;

      Some(Span {
        offset: region.base + allocation.offset,
        count,
        region: index as u32,
        allocation,
      })
    })
  }

  /// Returns the capacity to grow to for `count` more elements, at least double the current one.
  ///
  /// The new region holds at least twice `count`, because the allocator rounds a request up to its size bin and a
  /// region of exactly the requested size may not fit it.
  pub fn get_grown_capacity(&self, count: u32) -> u32 {
    self
      .capacity
      .saturating_mul(2)
      .max(self.capacity.saturating_add(count.max(1).saturating_mul(2)))
  }

  /// Returns the capacity to grow to so the new region holds `count` elements in spans of any sizes and order.
  ///
  /// The last of the spans finds only the room left for it, and its size is rounded up to its bin by at most an eighth.
  pub fn get_reserved_capacity(&self, count: u32) -> u32 {
    self.capacity.saturating_add(count).saturating_add(count / 8)
  }

  /// Extends the allocator to `capacity` elements, adding the new ones as a region.
  ///
  /// # Panics
  ///
  /// Panics when `capacity` is not above the current one.
  pub fn grow(&mut self, capacity: u32) {
    assert!(capacity > self.capacity, "A span allocator only grows");

    let added: u32 = capacity - self.capacity;
    // A node is a held span or a free range between two, so there are never more nodes than elements.
    let nodes: u32 = added.min(Self::REGION_SPANS * 2 - 1);

    self.regions.push(SpanRegion {
      allocator: Allocator::with_max_allocs(added, nodes + Self::SPARE_NODES),
      base: self.capacity,
    });
    self.capacity = capacity;
  }

  /// Frees a span's elements for later allocations; the span must not be written afterwards.
  pub fn free(&mut self, span: Span) {
    self.regions[span.region as usize].allocator.free(span.allocation);
  }
}
