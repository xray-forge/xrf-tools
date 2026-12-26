use crate::alloc::SpanWrites;
use crate::store::proxy_store::ProxyStore;

/// GPU buffer of a store's records, element for element.
///
/// Each sync uploads the changed records as contiguous runs. A buffer the store outgrew is copied into a larger one.
pub struct StoreMirror {
  label: &'static str,
  stride: u64,
  usage: wgpu::BufferUsages,
  buffer: wgpu::Buffer,
  /// Records the buffer has room for.
  capacity: u32,
  /// Records in the store at the last sync.
  count: u32,
  writes: SpanWrites,
  generation: u64,
}

impl StoreMirror {
  /// Minimum capacity in records, so a small store does not grow one record at a time.
  const MINIMUM: u32 = 64;

  /// Creates a mirror of records of `stride` bytes; `usage` gains the copy usages syncing and growing need.
  ///
  /// # Panics
  ///
  /// Panics when `stride` is not a multiple of four bytes, the unit of a copy.
  pub fn new(device: &wgpu::Device, label: &'static str, stride: u64, usage: wgpu::BufferUsages) -> Self {
    assert!(
      stride > 0 && stride.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
      "Store mirror '{label}' has a stride of {stride} bytes, not a multiple of {}",
      wgpu::COPY_BUFFER_ALIGNMENT
    );

    let usage: wgpu::BufferUsages = usage | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;

    Self {
      buffer: Self::create_buffer(device, label, stride, usage, Self::MINIMUM),
      label,
      stride,
      usage,
      capacity: Self::MINIMUM,
      count: 0,
      writes: SpanWrites::default(),
      generation: 0,
    }
  }

  pub fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Returns the record count at the last sync, the number a pass should read.
  pub fn get_count(&self) -> u32 {
    self.count
  }

  /// Returns the records the buffer has room for before it grows.
  pub fn get_capacity(&self) -> u32 {
    self.capacity
  }

  /// Returns the bytes of the buffer on the GPU.
  pub fn get_bytes(&self) -> u64 {
    self.buffer.size()
  }

  /// Returns a counter bumped each time a larger buffer replaces the current one, which makes anything bound to the old
  /// one stale.
  pub fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Uploads the records added, changed or moved since the last sync, each converted by `to_record`.
  ///
  /// # Panics
  ///
  /// Panics when a converted record is not `stride` bytes.
  pub fn sync<T, R: bytemuck::Pod>(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    store: &mut ProxyStore<T>,
    to_record: impl Fn(&T) -> R,
  ) {
    assert_eq!(
      size_of::<R>() as u64,
      self.stride,
      "Store mirror '{}' holds records of {} bytes",
      self.label,
      self.stride
    );

    let count: u32 = store.len() as u32;

    if count > self.capacity {
      self.grow(device, queue, count);
    }

    for dense in store.take_changed() {
      let record: R = to_record(&store.as_slice()[dense as usize]);

      self
        .writes
        .push(u64::from(dense) * self.stride, bytemuck::bytes_of(&record));
    }

    for (offset, bytes) in self.writes.take_runs() {
      queue.write_buffer(&self.buffer, offset, &bytes);
    }

    self.count = count;
  }

  fn grow(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, count: u32) {
    let capacity: u32 = count.next_power_of_two().max(self.capacity * 2);
    let grown: wgpu::Buffer = Self::create_buffer(device, self.label, self.stride, self.usage, capacity);
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some(self.label),
    });

    encoder.copy_buffer_to_buffer(&self.buffer, 0, &grown, 0, self.buffer.size());
    queue.submit([encoder.finish()]);
    self.buffer = grown;
    self.capacity = capacity;
    self.generation += 1;
  }

  fn create_buffer(
    device: &wgpu::Device,
    label: &'static str,
    stride: u64,
    usage: wgpu::BufferUsages,
    capacity: u32,
  ) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: u64::from(capacity) * stride,
      usage,
      mapped_at_creation: false,
    })
  }
}
