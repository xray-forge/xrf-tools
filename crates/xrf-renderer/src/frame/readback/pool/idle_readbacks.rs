/// Readback buffers no copy holds, kept for the next copy of their size until they have idled too long.
#[derive(Default)]
pub(crate) struct IdleReadbacks {
  /// Frames ended so far, which an idle buffer's age is counted in.
  frame: u64,
  buffers: Vec<IdleBuffer>,
}

/// A buffer set aside and the frame it went idle in.
struct IdleBuffer {
  buffer: wgpu::Buffer,
  since: u64,
}

impl IdleReadbacks {
  /// Takes an idle buffer of exactly `size` bytes, if one waits.
  pub(crate) fn take(&mut self, size: u64) -> Option<wgpu::Buffer> {
    let index: usize = self.buffers.iter().position(|idle| idle.buffer.size() == size)?;

    Some(self.buffers.swap_remove(index).buffer)
  }

  /// Sets `buffer` aside, unmapped and holding no copy on its way.
  pub(crate) fn give(&mut self, buffer: wgpu::Buffer) {
    self.buffers.push(IdleBuffer {
      buffer,
      since: self.frame,
    });
  }

  /// Ends a frame, dropping each buffer idle for `frames` frames or more.
  pub(crate) fn end_frame(&mut self, frames: u64) {
    self.frame += 1;

    let frame: u64 = self.frame;

    self.buffers.retain(|idle| frame - idle.since < frames);
  }

  /// Buffers set aside.
  #[cfg(test)]
  pub(crate) fn count(&self) -> usize {
    self.buffers.len()
  }
}
