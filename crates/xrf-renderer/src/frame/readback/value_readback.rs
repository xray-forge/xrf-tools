use std::marker::PhantomData;

use bytemuck::AnyBitPattern;
use xrf_error::XrfResult;

use crate::frame::readback::gpu_readback::GpuReadback;

/// A value of one type the GPU wrote, read back without ever waiting on it: a copy goes out with a frame, is asked for
/// once that frame is submitted, and is read a frame or more later, while the next copy waits its turn.
#[derive(Debug)]
pub(crate) struct ValueReadback<T> {
  readback: GpuReadback,
  value: PhantomData<fn() -> T>,
}

impl<T: AnyBitPattern> ValueReadback<T> {
  const SIZE: u64 = size_of::<T>() as u64;

  pub(crate) fn new(device: &wgpu::Device, label: &str) -> Self {
    Self {
      readback: GpuReadback::new(device, label, Self::SIZE),
      value: PhantomData,
    }
  }

  /// Whether no copy of it is on its way.
  pub(crate) fn is_free(&self) -> bool {
    self.readback.is_free()
  }

  /// Copies the value standing `offset` bytes into `source` out with the frame's work, unless an earlier copy is still
  /// on its way; answers whether it did.
  pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer, offset: u64) -> bool {
    if !self.readback.is_free() {
      return false;
    }

    encoder.copy_buffer_to_buffer(source, offset, self.readback.get_buffer(), 0, Self::SIZE);
    self.readback.mark_recorded();

    true
  }

  /// Asks for the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops the copy recorded with a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }

  /// The value once its copy is back, freeing it for the next; nothing while it is on its way.
  pub(crate) fn take(&self) -> Option<XrfResult<T>> {
    self
      .readback
      .take(|bytes| bytemuck::pod_read_unaligned(&bytes[..size_of::<T>()]))
  }
}
