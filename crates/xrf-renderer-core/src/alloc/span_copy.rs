/// A copy waiting for the next upload: `size` bytes of a buffer filled elsewhere, such as a staging buffer a loader
/// thread wrote, into a lane at `destination_offset`, as `wgpu::CommandEncoder::copy_buffer_to_buffer` takes them.
pub(crate) struct SpanCopy {
  pub source: wgpu::Buffer,
  pub source_offset: u64,
  pub destination_offset: u64,
  pub size: u64,
}
