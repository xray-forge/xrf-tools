/// One of a span buffer's parallel arrays: element `i` of every lane belongs to the same item.
#[derive(Clone, Copy, Debug)]
pub struct SpanLane {
  pub label: &'static str,
  /// Bytes per element.
  pub stride: u64,
}

impl SpanLane {
  pub const fn new(label: &'static str, stride: u64) -> Self {
    Self { label, stride }
  }

  /// Returns the descriptor of the lane's buffer of `capacity` elements.
  pub(super) fn describe(&self, usage: wgpu::BufferUsages, capacity: u32) -> wgpu::BufferDescriptor<'static> {
    wgpu::BufferDescriptor {
      label: Some(self.label),
      size: u64::from(capacity) * self.stride,
      usage,
      mapped_at_creation: false,
    }
  }
}
