/// A copy waiting for the next upload: bytes of a buffer filled elsewhere, such as a staging buffer a loader thread
/// wrote, into a lane at a byte offset.
pub(crate) struct SpanCopy {
  pub source: wgpu::Buffer,
  pub source_offset: u64,
  pub offset: u64,
  pub bytes: u64,
}
