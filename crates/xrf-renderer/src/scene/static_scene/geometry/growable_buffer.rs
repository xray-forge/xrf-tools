/// Storage buffer that grows by doubling as a scene loads, copying its content so offsets stay valid.
pub(crate) struct GrowableBuffer {
  label: &'static str,
  usage: wgpu::BufferUsages,
  buffer: wgpu::Buffer,
  length: u64,
}

impl GrowableBuffer {
  /// Initial size in bytes.
  const INITIAL: u64 = 64 * 1024;

  pub(crate) fn new(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages) -> Self {
    let usage: wgpu::BufferUsages = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;

    Self {
      buffer: Self::create(device, label, usage, Self::INITIAL),
      label,
      usage,
      length: 0,
    }
  }

  pub(crate) fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Appends bytes, growing the buffer if needed, and returns their offset.
  pub(crate) fn append(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
    bytes: &[u8],
  ) -> u64 {
    let start: u64 = self.length;
    let end: u64 = start + bytes.len() as u64;

    self.reserve(device, encoder, end);

    if !bytes.is_empty() {
      queue.write_buffer(&self.buffer, start, bytes);
    }

    self.length = end;

    start
  }

  /// Grows the buffer to at least `size` bytes, keeping its content; does nothing if it is large enough.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, size: u64) {
    if size <= self.buffer.size() {
      return;
    }

    let capacity: u64 = size
      .max(self.buffer.size() * 2)
      .next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT * 64);
    let grown: wgpu::Buffer = Self::create(device, self.label, self.usage, capacity);

    if self.length > 0 {
      encoder.copy_buffer_to_buffer(&self.buffer, 0, &grown, 0, self.length.next_multiple_of(4));
    }

    self.buffer = grown;
  }

  fn create(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage,
      mapped_at_creation: false,
    })
  }
}
