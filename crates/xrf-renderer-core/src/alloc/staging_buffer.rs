use std::sync::Arc;

use crate::alloc::staging_pool::StagingPool;

/// Buffer filled by a loader thread (`UploadContext::stage`) as the source of copies a frame records.
///
/// `recall` gives it back for another upload; one dropped without it is freed.
#[derive(Debug)]
pub struct StagingBuffer {
  buffer: wgpu::Buffer,
  pool: Arc<StagingPool>,
}

impl StagingBuffer {
  pub(super) fn new(buffer: wgpu::Buffer, pool: Arc<StagingPool>) -> Self {
    Self { buffer, pool }
  }

  /// Returns the buffer to copy from, which may be larger than its contents.
  pub fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Returns the buffer's size in bytes.
  pub fn get_size(&self) -> u64 {
    self.buffer.size()
  }

  /// Gives the buffer back once the GPU finishes `encoder`'s commands, which must be submitted with or after the last
  /// copy from it.
  pub fn recall(self, encoder: &wgpu::CommandEncoder) {
    let Self { buffer, pool } = self;
    let returned: wgpu::Buffer = buffer.clone();

    encoder.map_buffer_on_submit(&buffer, wgpu::MapMode::Write, .., move |mapped| {
      if mapped.is_ok() {
        pool.put(returned);
      }
    });
  }
}
