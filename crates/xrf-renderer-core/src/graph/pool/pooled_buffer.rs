/// Pooled buffer and the last frame that used it.
pub(crate) struct PooledBuffer {
  pub buffer: wgpu::Buffer,
  pub last_frame: u64,
}
