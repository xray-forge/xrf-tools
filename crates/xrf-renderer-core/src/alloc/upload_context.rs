use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_error::XrfResult;

use crate::alloc::buffer_init::BufferInit;
use crate::alloc::staging_buffer::StagingBuffer;
use crate::alloc::staging_pool::StagingPool;

/// Device for loader threads, which stage uploads in reused buffers and make GPU resources one at a time.
///
/// A device makes one resource at a time anyway, in the order asked, so loaders asking together would hold the render
/// thread's own request behind all of theirs. Clones share the buffers and the turn.
#[derive(Clone, Debug)]
pub struct UploadContext {
  device: wgpu::Device,
  staging: Arc<StagingPool>,
  /// Turn of the loader making or freeing a resource. The render thread never takes it.
  turn: Arc<Mutex<()>>,
}

impl UploadContext {
  /// Creates a context on `device` without staging buffers.
  pub fn new(device: &wgpu::Device) -> Self {
    Self {
      device: device.clone(),
      staging: Arc::default(),
      turn: Arc::default(),
    }
  }

  /// Returns the device, for its limits and error scopes.
  pub fn get_device(&self) -> &wgpu::Device {
    &self.device
  }

  /// Creates a texture once no other loader makes a resource.
  pub fn create_texture(&self, descriptor: &wgpu::TextureDescriptor<'_>) -> wgpu::Texture {
    let _turn: MutexGuard<'_, ()> = self.take_turn();

    self.device.create_texture(descriptor)
  }

  /// Returns a staging buffer whose first `size` bytes are written by `fill`, for copies recorded later. The rest of
  /// it, and what `fill` leaves out, may hold an earlier upload.
  ///
  /// `size` is a positive multiple of four, and `label` names the upload in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is lost or cannot make the buffer.
  pub fn stage(&self, label: &str, size: u64, fill: impl FnOnce(&mut wgpu::BufferViewMut)) -> XrfResult<StagingBuffer> {
    let buffer: wgpu::Buffer = self.staging.take(size).unwrap_or_else(|| {
      let _turn: MutexGuard<'_, ()> = self.take_turn();

      BufferInit::create_mapped(
        &self.device,
        Some("staging"),
        StagingPool::get_capacity(size),
        wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
      )
    });
    let filled: Result<(), wgpu::MapRangeError> = BufferInit::fill(&buffer, size, fill);

    BufferInit::check(buffer, filled, label).map(|buffer| StagingBuffer::new(buffer, Arc::clone(&self.staging)))
  }

  /// Takes one staging buffer that is no longer needed at `now`, for a loader thread to free with `free`.
  pub fn take_stale(&self, now: Instant) -> Option<wgpu::Buffer> {
    self.staging.take_stale(now)
  }

  /// Frees `buffer` once no other loader makes a resource. It takes milliseconds, so never on the render thread.
  pub fn free(&self, buffer: wgpu::Buffer) {
    let _turn: MutexGuard<'_, ()> = self.take_turn();

    drop(buffer);
  }

  fn take_turn(&self) -> MutexGuard<'_, ()> {
    self.turn.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
