use crate::alloc::upload_slice::UploadSlice;

/// One frame's uniforms and per-pass data, packed into one buffer, uploaded in one write and bound at dynamic offsets.
///
/// A value pushed during the frame is valid from its `flush` until the next frame's, which the queue orders after the
/// frame that read it.
pub struct UploadRing {
  label: &'static str,
  usage: wgpu::BufferUsages,
  alignment: u32,
  buffer: wgpu::Buffer,
  staging: Vec<u8>,
  generation: u64,
}

impl UploadRing {
  /// Creates a ring of `capacity` initial bytes, aligned for both uniform and storage dynamic offsets.
  ///
  /// `usage` gains the copy usage its write needs.
  pub fn new(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages, capacity: u64) -> Self {
    let limits: wgpu::Limits = device.limits();
    let usage: wgpu::BufferUsages = usage | wgpu::BufferUsages::COPY_DST;

    Self {
      buffer: Self::create_buffer(device, label, usage, capacity.max(256)),
      label,
      usage,
      alignment: limits
        .min_uniform_buffer_offset_alignment
        .max(limits.min_storage_buffer_offset_alignment),
      staging: Vec::new(),
      generation: 0,
    }
  }

  pub fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Returns a counter bumped each time `flush` replaces the buffer with a larger one, which makes anything bound to it
  /// stale.
  pub fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Returns the alignment of every pushed value's offset, in bytes.
  pub fn get_alignment(&self) -> u32 {
    self.alignment
  }

  /// Returns the bytes pushed this frame, padding included.
  pub fn get_pushed(&self) -> u64 {
    self.staging.len() as u64
  }

  /// Queues `value` at the next aligned offset and returns its place in the buffer.
  pub fn push<T: bytemuck::Pod>(&mut self, value: &T) -> UploadSlice {
    self.push_bytes(bytemuck::bytes_of(value))
  }

  /// Queues `bytes` at the next aligned offset, padded to whole words, and returns their place in the buffer.
  pub fn push_bytes(&mut self, bytes: &[u8]) -> UploadSlice {
    let offset: usize = self.staging.len().next_multiple_of(self.alignment as usize);

    self.staging.resize(offset, 0);
    self.staging.extend_from_slice(bytes);
    // A write moves whole four-byte words.
    self.staging.resize(
      self
        .staging
        .len()
        .next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT as usize),
      0,
    );

    UploadSlice {
      offset: offset as u32,
      size: bytes.len() as u32,
    }
  }

  /// Uploads this frame's values in one write, first replacing a buffer too small for them, and starts the next frame.
  pub fn flush(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
    if self.staging.len() as u64 > self.buffer.size() {
      let capacity: u64 = (self.staging.len() as u64).next_power_of_two();

      self.buffer = Self::create_buffer(device, self.label, self.usage, capacity);
      self.generation += 1;
    }

    if !self.staging.is_empty() {
      queue.write_buffer(&self.buffer, 0, &self.staging);
    }

    self.staging.clear();
  }

  /// Drops the values of a frame that never executed, so the next frame starts empty.
  pub fn discard(&mut self) {
    self.staging.clear();
  }

  fn create_buffer(
    device: &wgpu::Device,
    label: &'static str,
    usage: wgpu::BufferUsages,
    capacity: u64,
  ) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: capacity,
      usage,
      mapped_at_creation: false,
    })
  }
}
