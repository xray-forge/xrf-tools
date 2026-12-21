use xrf_error::{XrfError, XrfResult};

use crate::alloc::span::Span;
use crate::alloc::span_allocator::SpanAllocator;
use crate::alloc::span_copy::SpanCopy;
use crate::alloc::span_lane::SpanLane;
use crate::alloc::span_writes::SpanWrites;

/// GPU buffers of fixed-size elements that ranges are taken from and given back to, so a scene's contents can be added
/// and removed. Its lanes are parallel arrays sharing one allocator, so a range addresses the same elements of each.
/// Growing copies each lane into one twice the size; a held range keeps its offset. Writes wait for `flush`, which
/// uploads them as few contiguous runs, and so do copies from buffers filled elsewhere, which land after the writes.
pub struct SpanBuffer {
  usage: wgpu::BufferUsages,
  lanes: Vec<LaneBuffer>,
  allocator: SpanAllocator,
  generation: u64,
}

/// One lane's buffer and the writes and copies waiting for it.
struct LaneBuffer {
  lane: SpanLane,
  buffer: wgpu::Buffer,
  writes: SpanWrites,
  copies: Vec<SpanCopy>,
}

impl SpanBuffer {
  /// A buffer of `capacity` elements of `stride` bytes; `usage` gains the copies growing needs.
  ///
  /// # Panics
  ///
  /// When `stride` is not a whole number of the four bytes a copy moves.
  pub fn new(
    device: &wgpu::Device,
    label: &'static str,
    stride: u64,
    usage: wgpu::BufferUsages,
    capacity: u32,
  ) -> Self {
    Self::with_lanes(device, &[SpanLane::new(label, stride)], usage, capacity)
  }

  /// Parallel buffers of `capacity` elements, one a lane, each element of the size its lane gives.
  ///
  /// # Panics
  ///
  /// When there is no lane, or a lane's stride is not a whole number of the four bytes a copy moves.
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
          buffer: create_buffer(device, lane, usage, allocator.get_capacity()),
          writes: SpanWrites::default(),
          copies: Vec::new(),
        })
        .collect(),
      usage,
      allocator,
      generation: 0,
    }
  }

  /// The first lane's buffer.
  pub fn get_buffer(&self) -> &wgpu::Buffer {
    self.get_lane(0)
  }

  /// A lane's buffer, by its place in the lanes it was made with.
  pub fn get_lane(&self, lane: usize) -> &wgpu::Buffer {
    &self.lanes[lane].buffer
  }

  /// Changes each time the buffers are replaced by larger ones, after which anything bound to the old ones is stale.
  pub fn get_generation(&self) -> u64 {
    self.generation
  }

  pub fn get_capacity(&self) -> u32 {
    self.allocator.get_capacity()
  }

  pub fn get_free(&self) -> u32 {
    self.allocator.get_free()
  }

  /// Bytes its lanes hold on the GPU, held or free.
  pub fn get_bytes(&self) -> u64 {
    self.lanes.iter().map(|lane| lane.buffer.size()).sum()
  }

  /// A range of `count` elements, growing the buffers when no region has room. Growing submits its copies at once;
  /// writes still queued go to the grown buffers at the next `flush`, after the copies.
  ///
  /// # Errors
  ///
  /// Returns an error when a lane would outgrow what the device allows.
  pub fn allocate(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, count: u32) -> XrfResult<Span> {
    if let Some(span) = self.allocator.allocate(count) {
      return Ok(span);
    }

    self.grow_to(device, queue, self.allocator.get_grown_capacity(count))?;

    self.allocator.allocate(count).ok_or_else(|| {
      XrfError::internal(format!(
        "Span buffer '{}' has no room for {count} after growing",
        self.lanes[0].lane.label
      ))
    })
  }

  /// Grows once, where its free room is short of `count` elements, by a region of `count`, as when what is coming is
  /// known ahead: one copy rather than doublings and copies as it arrives. A span never straddles two regions, so the
  /// new region holds what is coming on its own, and the free room left in the others stays for later spans.
  ///
  /// # Errors
  ///
  /// Returns an error when a lane would outgrow what the device allows.
  pub fn reserve(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, count: u32) -> XrfResult<()> {
    if self.allocator.get_free() < count {
      self.grow_to(device, queue, self.allocator.get_capacity().saturating_add(count))?;
    }

    Ok(())
  }

  /// Makes every lane `capacity` elements long, copying what it held and submitting the copies at once.
  fn grow_to(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, capacity: u32) -> XrfResult<()> {
    for lane in &self.lanes {
      let bytes: u64 = u64::from(capacity) * lane.lane.stride;

      if bytes > device.limits().max_buffer_size {
        return Err(XrfError::invalid(format!(
          "Span buffer '{}' would grow to {bytes} bytes, past the device's {}",
          lane.lane.label,
          device.limits().max_buffer_size
        )));
      }
    }

    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some(self.lanes[0].lane.label),
    });

    for lane in &mut self.lanes {
      let grown: wgpu::Buffer = create_buffer(device, &lane.lane, self.usage, capacity);

      encoder.copy_buffer_to_buffer(&lane.buffer, 0, &grown, 0, lane.buffer.size());
      lane.buffer = grown;
    }

    queue.submit([encoder.finish()]);
    self.allocator.grow(capacity);
    self.generation += 1;

    Ok(())
  }

  /// Gives a span's elements back for a later allocation; what it held stays in the buffer until overwritten, so
  /// `clear` it first where a reader walks the whole buffer.
  pub fn free(&mut self, span: Span) {
    self.allocator.free(span);
  }

  /// Queues `bytes` for the first lane's elements of the span from its `first`, written at the next `flush`.
  ///
  /// # Panics
  ///
  /// When the bytes reach past the span or do not fill whole elements.
  pub fn write(&mut self, span: &Span, first: u32, bytes: &[u8]) {
    self.write_lane(span, 0, first, bytes);
  }

  /// Queues `bytes` for a lane's elements of the span from its `first`, written at the next `flush`.
  ///
  /// # Panics
  ///
  /// When the bytes reach past the span or do not fill whole elements.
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

  /// Queues a copy of `count` elements of `source` from `source_offset` bytes into the first lane's elements of the
  /// span from its `first`, made at the next `flush` after its writes: what a loader thread staged lands with no copy
  /// on the calling thread.
  ///
  /// # Panics
  ///
  /// When the elements reach past the span or past `source`.
  pub fn copy(&mut self, span: &Span, first: u32, source: &wgpu::Buffer, source_offset: u64, count: u32) {
    if count == 0 {
      return;
    }

    let lane: &mut LaneBuffer = &mut self.lanes[0];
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

  /// Queues zeros over every lane's elements of the span, so what a shader walking the whole buffer meets there reads
  /// as nothing once the span is freed.
  pub fn clear(&mut self, span: &Span) {
    for lane in &mut self.lanes {
      let zeros: Vec<u8> = vec![0; (u64::from(span.count) * lane.lane.stride) as usize];

      lane.writes.push(u64::from(span.offset) * lane.lane.stride, &zeros);
    }
  }

  /// Uploads the queued writes, a run of contiguous bytes at a time, then submits the queued copies, which land after
  /// them.
  pub fn flush(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
    for lane in &mut self.lanes {
      for (offset, bytes) in lane.writes.take_runs() {
        queue.write_buffer(&lane.buffer, offset, &bytes);
      }
    }

    if self.lanes.iter().all(|lane| lane.copies.is_empty()) {
      return;
    }

    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some(self.lanes[0].lane.label),
    });

    for lane in &mut self.lanes {
      for copy in lane.copies.drain(..) {
        encoder.copy_buffer_to_buffer(
          &copy.source,
          copy.source_offset,
          &lane.buffer,
          copy.destination_offset,
          copy.size,
        );
      }
    }

    queue.submit([encoder.finish()]);
  }
}

fn create_buffer(device: &wgpu::Device, lane: &SpanLane, usage: wgpu::BufferUsages, capacity: u32) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(lane.label),
    size: u64::from(capacity) * lane.stride,
    usage,
    mapped_at_creation: false,
  })
}
