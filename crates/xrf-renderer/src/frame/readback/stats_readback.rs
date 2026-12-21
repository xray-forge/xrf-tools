use crate::frame::readback::value_readback::ValueReadback;

/// The latest of a few words the GPU counts each frame, read back without waiting on it (`ValueReadback`).
pub(crate) struct StatsReadback {
  readback: ValueReadback<[u32; 4]>,
  values: [u32; 4],
}

impl StatsReadback {
  /// Bytes a copy takes from its source.
  pub(crate) const BYTES: u64 = size_of::<[u32; 4]>() as u64;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      readback: ValueReadback::new(device, "stats readback"),
      values: [0; 4],
    }
  }

  /// Copies the counts out with this frame's work, unless an earlier copy is still on its way.
  pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer, offset: u64) {
    self.readback.record(encoder, source, offset);
  }

  /// Asks for the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops the copy recorded with a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }

  /// The latest counts read back, refreshed once a mapped copy is there.
  pub(crate) fn take(&mut self) -> [u32; 4] {
    if let Some(Ok(values)) = self.readback.take() {
      self.values = values;
    }

    self.values
  }
}
