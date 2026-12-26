use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::idle_readbacks::IdleReadbacks;

/// Pool of buffers for frame-sized copies back to the CPU: captures, screenshots, sequences and recordings.
///
/// Buffers are leased by size and returned from any thread when their last holder drops them. A buffer is dropped after
/// [`Self::IDLE_FRAMES`] idle frames, or at once when it outlives the pool.
pub(crate) struct ReadbackPool {
  device: wgpu::Device,
  idle: Arc<Mutex<IdleReadbacks>>,
}

impl ReadbackPool {
  /// Frames an idle buffer is kept, a few seconds at a game's frame rate.
  pub(crate) const IDLE_FRAMES: u64 = 240;

  pub(crate) fn new(device: wgpu::Device) -> Self {
    Self {
      device,
      idle: Arc::new(Mutex::new(IdleReadbacks::default())),
    }
  }

  /// Leases a free buffer of `size` bytes, reusing an idle one of that size.
  pub(crate) fn lease(&self, size: u64) -> GpuReadback {
    let buffer: wgpu::Buffer = self
      .lock()
      .take(size)
      .unwrap_or_else(|| GpuReadback::create_buffer(&self.device, "frame readback", size));

    GpuReadback::new_leased(buffer, Arc::downgrade(&self.idle))
  }

  /// Ends a frame and drops the buffers that have been idle too long.
  pub(crate) fn end_frame(&self) {
    self.lock().end_frame(Self::IDLE_FRAMES);
  }

  /// Returns the number of idle buffers.
  #[cfg(test)]
  pub(crate) fn count_idle(&self) -> usize {
    self.lock().count()
  }

  /// Locks the idle buffers. A poisoned lock is safe to use, since every change is a single push, remove or retain.
  fn lock(&self) -> MutexGuard<'_, IdleReadbacks> {
    self.idle.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
