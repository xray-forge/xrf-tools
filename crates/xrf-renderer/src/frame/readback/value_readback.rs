use std::marker::PhantomData;

use bytemuck::AnyBitPattern;
use xrf_error::XrfResult;

use crate::frame::readback::gpu_readback::GpuReadback;

/// GPU-written value read back without waiting: the copy is recorded with a frame, requested once that frame is
/// submitted, and read one or more frames later. Only one copy is pending at a time.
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

  /// Returns whether no copy is pending.
  pub(crate) fn is_free(&self) -> bool {
    self.readback.is_free()
  }

  /// Records a copy of the value `offset` bytes into `source`, unless an earlier one is still pending; returns whether
  /// it did.
  pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer, offset: u64) -> bool {
    if !self.readback.is_free() {
      return false;
    }

    encoder.copy_buffer_to_buffer(source, offset, self.readback.get_buffer(), 0, Self::SIZE);
    self.readback.mark_recorded();

    true
  }

  /// Requests the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops a copy recorded in a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }

  /// Returns the value once its copy is back and frees the buffer, or `None` while it is pending.
  pub(crate) fn take(&self) -> Option<XrfResult<T>> {
    self
      .readback
      .take(|bytes| bytemuck::pod_read_unaligned(&bytes[..size_of::<T>()]))
  }
}
