use std::sync::Arc;

use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;

/// A recording frame drawn this frame: the viewport's finished frame at the recording's size, copied to a ring buffer.
pub(crate) struct RecordShot {
  /// Its buffer's index in the ring.
  pub(crate) slot: usize,
  readback: Arc<GpuReadback>,
  rows: CopiedRows,
}

impl RecordShot {
  /// Recording frame format: BGRA, as Media Foundation's RGB32 takes it.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

  pub(crate) fn new(slot: usize, readback: Arc<GpuReadback>, rows: CopiedRows) -> Self {
    Self { slot, readback, rows }
  }

  /// The recording's size in pixels.
  pub(crate) fn get_size(&self) -> (u32, u32) {
    self.rows.get_size()
  }

  /// Encodes the copy out of `texture`, which must be at the recording's size; requested back after submission.
  pub(crate) fn encode(&self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
    self.rows.record(encoder, texture.as_image_copy(), &self.readback);
  }
}
