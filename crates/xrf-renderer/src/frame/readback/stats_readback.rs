use crate::frame::readback::value_readback::ValueReadback;

/// Latest values of four counters the GPU writes each frame, read back without waiting.
pub(crate) struct StatsReadback {
  readback: ValueReadback<[u32; 4]>,
  values: [u32; 4],
}

impl StatsReadback {
  /// Bytes copied from the source buffer.
  pub(crate) const BYTES: u64 = size_of::<[u32; 4]>() as u64;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      readback: ValueReadback::new(device, "stats readback"),
      values: [0; 4],
    }
  }

  /// Records the copy of the counters, unless an earlier copy is still pending.
  pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer, offset: u64) {
    self.readback.record(encoder, source, offset);
  }

  /// Requests the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops a copy recorded in a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }

  /// Returns the latest counters read back.
  pub(crate) fn take(&mut self) -> [u32; 4] {
    if let Some(Ok(values)) = self.readback.take() {
      self.values = values;
    }

    self.values
  }
}
