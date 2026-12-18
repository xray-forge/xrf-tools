use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::idle_readbacks::IdleReadbacks;

/// The renderer's buffers for frame-sized copies back to the CPU (captures, screenshots, sequence and recording frames):
/// leased by size, taken back when the last holder of a copy lets it go, on whatever thread that is, and dropped once
/// idle for [`Self::IDLE_FRAMES`] frames, so a shot taken again or a recording's steady frames make no buffer.
///
/// A copy outliving the pool, its GPU gone, drops its buffer rather than returning it.
pub(crate) struct ReadbackPool {
  device: wgpu::Device,
  idle: Arc<Mutex<IdleReadbacks>>,
}

impl ReadbackPool {
  /// Frames an idle buffer is kept: a few seconds at a game's frame rate.
  pub(crate) const IDLE_FRAMES: u64 = 240;

  pub(crate) fn new(device: wgpu::Device) -> Self {
    Self {
      device,
      idle: Arc::new(Mutex::new(IdleReadbacks::default())),
    }
  }

  /// A readback of `size` bytes, free for a copy: an idle buffer of that size, else a new one.
  pub(crate) fn lease(&self, size: u64) -> GpuReadback {
    let buffer: wgpu::Buffer = self
      .lock()
      .take(size)
      .unwrap_or_else(|| GpuReadback::create_buffer(&self.device, "frame readback", size));

    GpuReadback::new_leased(buffer, Arc::downgrade(&self.idle))
  }

  /// Ends a frame, dropping the buffers idle too long.
  pub(crate) fn end_frame(&self) {
    self.lock().end_frame(Self::IDLE_FRAMES);
  }

  /// Buffers idle in it.
  #[cfg(test)]
  pub(crate) fn count_idle(&self) -> usize {
    self.lock().count()
  }

  /// Its idle buffers, which a holder of a poisoned lock left whole: each change is one push, remove or retain.
  fn lock(&self) -> MutexGuard<'_, IdleReadbacks> {
    self.idle.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
