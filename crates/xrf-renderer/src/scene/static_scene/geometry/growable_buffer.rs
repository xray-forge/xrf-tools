use xrf_renderer_core::{BufferInit, FrameEncoder};

/// Storage buffer that grows by doubling as a scene loads, copying its content so offsets stay valid. Its writes and
/// copies are recorded in the frame's encoder.
pub(crate) struct GrowableBuffer {
  label: &'static str,
  usage: wgpu::BufferUsages,
  buffer: wgpu::Buffer,
  length: u64,
}

impl GrowableBuffer {
  /// Initial size in bytes.
  const INITIAL: usize = 64 * 1024;

  /// Creates a buffer that starts with `contents`.
  pub(crate) fn new(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages, contents: &[u8]) -> Self {
    let usage: wgpu::BufferUsages = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    let mut initial: Vec<u8> = contents.to_vec();

    initial.resize(contents.len().max(Self::INITIAL), 0);

    Self {
      buffer: BufferInit::create(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents: &initial,
          usage,
        },
      ),
      label,
      usage,
      length: contents.len() as u64,
    }
  }

  pub(crate) fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Appends bytes, growing the buffer if needed, and returns their offset.
  pub(crate) fn append(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder, bytes: &[u8]) -> u64 {
    let start: u64 = self.length;
    let end: u64 = start + bytes.len() as u64;

    self.reserve(device, encoder, end);

    encoder.write_buffer(&self.buffer, start, bytes);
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
    let grown: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(self.label),
      size: capacity,
      usage: self.usage,
      mapped_at_creation: false,
    });

    if self.length > 0 {
      encoder.copy_buffer_to_buffer(&self.buffer, 0, &grown, 0, self.length.next_multiple_of(4));
    }

    self.buffer = grown;
  }
}
