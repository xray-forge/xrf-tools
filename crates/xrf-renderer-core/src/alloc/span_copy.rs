/// Queued copy of `size` bytes from a buffer filled elsewhere into a lane, as `copy_buffer_to_buffer` takes it.
pub(crate) struct SpanCopy {
  pub source: wgpu::Buffer,
  pub source_offset: u64,
  pub destination_offset: u64,
  pub size: u64,
}
