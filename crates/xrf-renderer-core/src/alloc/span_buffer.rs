use xrf_error::{XrfError, XrfResult};

use crate::alloc::frame_encoder::FrameEncoder;
use crate::alloc::span::Span;
use crate::alloc::span_allocator::SpanAllocator;
use crate::alloc::span_copy::SpanCopy;
use crate::alloc::span_growth::SpanGrowth;
use crate::alloc::span_growth_plan::SpanGrowthPlan;
use crate::alloc::span_lane::SpanLane;
use crate::alloc::span_writes::SpanWrites;

/// GPU buffers of fixed-size elements from which ranges are allocated and freed, for data that persists and changes.
///
/// The lanes are parallel arrays sharing one allocator, so a range addresses the same elements of each. Growing copies
/// each lane into a larger buffer, and a held range keeps its offset.
///
/// Writes wait for [`Self::flush`], which uploads them as contiguous runs, then copies. All of it is recorded in the
/// frame's encoder, which must be submitted, so growing keeps what the frame recorded before it.
pub struct SpanBuffer {
  usage: wgpu::BufferUsages,
  lanes: Vec<LaneBuffer>,
  allocator: SpanAllocator,
  generation: u64,
}

/// A lane's buffer with its queued writes and copies.
struct LaneBuffer {
  lane: SpanLane,
  buffer: wgpu::Buffer,
  writes: SpanWrites,
  copies: Vec<SpanCopy>,
}

impl SpanBuffer {
  /// Creates a buffer of `capacity` elements of `stride` bytes; `usage` gains the copy usages growing needs.
  ///
  /// # Panics
  ///
  /// Panics when `stride` is not a multiple of four bytes, the unit of a copy.
  pub fn new(
    device: &wgpu::Device,
    label: &'static str,
    stride: u64,
    usage: wgpu::BufferUsages,
    capacity: u32,
  ) -> Self {
    Self::with_lanes(device, &[SpanLane::new(label, stride)], usage, capacity)
  }

  /// Creates one buffer of `capacity` elements per lane, each with its lane's stride.
  ///
  /// # Panics
  ///
  /// Panics when there is no lane, or a lane's stride is not a multiple of four bytes, the unit of a copy.
  pub fn with_lanes(device: &wgpu::Device, lanes: &[SpanLane], usage: wgpu::BufferUsages, capacity: u32) -> Self {
    assert!(!lanes.is_empty(), "A span buffer holds a lane at least");

    for lane in lanes {
      assert!(
        lane.stride > 0 && lane.stride.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        "Span buffer '{}' has a stride of {} bytes, not a multiple of {}",
        lane.label,
        lane.stride,
        wgpu::COPY_BUFFER_ALIGNMENT
      );
    }

    let usage: wgpu::BufferUsages = usage | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
    let allocator: SpanAllocator = SpanAllocator::new(capacity);

    Self {
      lanes: lanes
        .iter()
        .map(|lane| LaneBuffer {
          lane: *lane,
          buffer: device.create_buffer(&lane.describe(usage, allocator.get_capacity())),
          writes: SpanWrites::default(),
          copies: Vec::new(),
        })
        .collect(),
      usage,
      allocator,
      generation: 0,
    }
  }

  /// Returns the first lane's buffer.
  pub fn get_buffer(&self) -> &wgpu::Buffer {
    self.get_lane(0)
  }

  /// Returns a lane's buffer by its index in the lanes given at creation.
  pub fn get_lane(&self, lane: usize) -> &wgpu::Buffer {
    &self.lanes[lane].buffer
  }

  /// Returns a counter bumped each time larger buffers replace the current ones, which makes anything bound to the old
  /// ones stale.
  pub fn get_generation(&self) -> u64 {
    self.generation
  }

  pub fn get_capacity(&self) -> u32 {
    self.allocator.get_capacity()
  }

  pub fn get_free(&self) -> u32 {
    self.allocator.get_free()
  }

  /// Returns the bytes of every lane on the GPU, held or free.
  pub fn get_bytes(&self) -> u64 {
    self.lanes.iter().map(|lane| lane.buffer.size()).sum()
  }

  /// Allocates `count` elements, growing the buffers when no region has room.
  ///
  /// Writes still queued go to the grown buffers at the next `flush`.
  ///
  /// # Errors
  ///
  /// Returns an error when a lane would grow past the device's `max_buffer_size`.
  pub fn allocate(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder, count: u32) -> XrfResult<Span> {
    if let Some(span) = self.try_allocate(count) {
      return Ok(span);
    }

    let growth: SpanGrowth = self
      .plan_growth(&device.limits(), self.allocator.get_grown_capacity(count))?
      .make_with(|descriptor| device.create_buffer(descriptor));

    self.adopt(encoder, growth);

    self.try_allocate(count).ok_or_else(|| {
      XrfError::internal(format!(
        "Span buffer '{}' has no room for {count} after growing",
        self.lanes[0].lane.label
      ))
    })
  }

  /// Allocates `count` elements from the room the buffers have, or returns `None` when no region has enough.
  pub fn try_allocate(&mut self, count: u32) -> Option<Span> {
    self.allocator.allocate(count)
  }

  /// Returns the growth that holds `count` more elements, or `None` when as many are free. One growth replaces the
  /// repeated doublings of elements arriving a few at a time.
  ///
  /// A span never straddles two regions, so the new region holds all `count` on its own, in spans of any sizes, and
  /// room free in the others stays for later spans.
  ///
  /// # Errors
  ///
  /// Returns an error when a lane would grow past the `max_buffer_size` of the device's `limits`.
  pub fn plan_reserve(&self, limits: &wgpu::Limits, count: u32) -> XrfResult<Option<SpanGrowthPlan>> {
    if self.allocator.get_free() >= count {
      return Ok(None);
    }

    self
      .plan_growth(limits, self.allocator.get_reserved_capacity(count))
      .map(Some)
  }

  /// Replaces every lane's buffer by the growth's larger one, copying the old contents.
  ///
  /// A growth planned before the buffers grew as large on their own is dropped.
  ///
  /// # Panics
  ///
  /// Panics when the growth was planned for a buffer of other lanes.
  pub fn adopt(&mut self, encoder: &mut FrameEncoder, growth: SpanGrowth) {
    let SpanGrowth { capacity, buffers } = growth;

    assert_eq!(buffers.len(), self.lanes.len(), "A growth has a buffer for each lane");

    if capacity <= self.allocator.get_capacity() {
      return;
    }

    for (lane, grown) in self.lanes.iter_mut().zip(buffers) {
      encoder.copy_buffer_to_buffer(&lane.buffer, 0, &grown, 0, lane.buffer.size());
      lane.buffer = grown;
    }

    self.allocator.grow(capacity);
    self.generation += 1;
  }

  /// Returns the growth of every lane to `capacity` elements, or an error when one would not fit the device.
  fn plan_growth(&self, limits: &wgpu::Limits, capacity: u32) -> XrfResult<SpanGrowthPlan> {
    for LaneBuffer { lane, .. } in &self.lanes {
      let bytes: u64 = u64::from(capacity) * lane.stride;

      if bytes > limits.max_buffer_size {
        return Err(XrfError::invalid(format!(
          "Span buffer '{}' would grow to {bytes} bytes, past the device's {}",
          lane.label, limits.max_buffer_size
        )));
      }
    }

    Ok(SpanGrowthPlan {
      lanes: self.lanes.iter().map(|lane| lane.lane).collect(),
      usage: self.usage,
      capacity,
    })
  }

  /// Frees a span's elements for later allocations.
  ///
  /// Its bytes stay in the buffer until overwritten, so [`Self::clear`] it first when a shader walks the whole buffer.
  pub fn free(&mut self, span: Span) {
    self.allocator.free(span);
  }

  /// Queues `bytes` for the first lane, starting at the span's element `first`, for the next `flush`.
  ///
  /// # Panics
  ///
  /// Panics when the bytes reach past the span or do not fill whole elements.
  pub fn write(&mut self, span: &Span, first: u32, bytes: &[u8]) {
    self.write_lane(span, 0, first, bytes);
  }

  /// Queues `bytes` for one lane, starting at the span's element `first`, for the next `flush`.
  ///
  /// # Panics
  ///
  /// Panics when the bytes reach past the span or do not fill whole elements.
  pub fn write_lane(&mut self, span: &Span, lane: usize, first: u32, bytes: &[u8]) {
    let lane: &mut LaneBuffer = &mut self.lanes[lane];
    let stride: u64 = lane.lane.stride;
    let elements: u64 = bytes.len() as u64 / stride;

    assert!(
      (bytes.len() as u64).is_multiple_of(stride) && u64::from(first) + elements <= u64::from(span.count),
      "A write of {} bytes from element {first} does not fit span buffer '{}''s span of {} elements of {stride} bytes",
      bytes.len(),
      lane.lane.label,
      span.count,
    );

    lane
      .writes
      .push((u64::from(span.offset) + u64::from(first)) * stride, bytes);
  }

  /// Queues a copy of `count` elements from byte `source_offset` of `source` into the first lane, starting at the
  /// span's element `first`.
  ///
  /// The next `flush` records it after the writes. A buffer staged by a loader thread lands this way without a copy on
  /// the calling thread.
  ///
  /// # Panics
  ///
  /// Panics when the elements reach past the span or past `source`.
  pub fn copy_lane(
    &mut self,
    span: &Span,
    lane: usize,
    first: u32,
    source: &wgpu::Buffer,
    source_offset: u64,
    count: u32,
  ) {
    if count == 0 {
      return;
    }

    let lane: &mut LaneBuffer = &mut self.lanes[lane];
    let bytes: u64 = u64::from(count) * lane.lane.stride;

    assert!(
      u64::from(first) + u64::from(count) <= u64::from(span.count) && source_offset + bytes <= source.size(),
      "A copy of {count} elements from element {first} does not fit span buffer '{}''s span of {} elements, or its \
       source",
      lane.lane.label,
      span.count,
    );

    lane.copies.push(SpanCopy {
      source: source.clone(),
      source_offset,
      destination_offset: (u64::from(span.offset) + u64::from(first)) * lane.lane.stride,
      size: bytes,
    });
  }

  /// Queues zeros over the span in every lane, so a shader walking the whole buffer reads nothing there after it is
  /// freed.
  pub fn clear(&mut self, span: &Span) {
    for lane in &mut self.lanes {
      let zeros: Vec<u8> = vec![0; (u64::from(span.count) * lane.lane.stride) as usize];

      lane.writes.push(u64::from(span.offset) * lane.lane.stride, &zeros);
    }
  }

  /// Uploads the queued writes as contiguous runs, then records the queued copies, which land after them.
  pub fn flush(&mut self, encoder: &mut FrameEncoder) {
    for LaneBuffer {
      buffer, writes, copies, ..
    } in &mut self.lanes
    {
      writes.take_runs(|offset, bytes| encoder.write_buffer(buffer, offset, bytes));

      for copy in copies.drain(..) {
        encoder.copy_buffer_to_buffer(
          &copy.source,
          copy.source_offset,
          buffer,
          copy.destination_offset,
          copy.size,
        );
      }
    }
  }
}
