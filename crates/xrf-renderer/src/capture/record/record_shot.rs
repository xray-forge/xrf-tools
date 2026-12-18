use std::sync::Arc;

use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::readback_copy::ReadbackCopy;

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

  /// The copy of the finished frame presented at the recording's size into its ring buffer.
  pub(crate) fn get_copy(&self) -> ReadbackCopy<'_> {
    ReadbackCopy {
      rows: self.rows,
      readback: &self.readback,
    }
  }
}
