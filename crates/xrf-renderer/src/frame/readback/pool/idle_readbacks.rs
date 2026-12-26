/// Unused readback buffers, kept for the next copy of the same size until they have been idle too long.
#[derive(Default)]
pub(crate) struct IdleReadbacks {
  /// Frames ended so far, from which idle time is counted.
  frame: u64,
  buffers: Vec<IdleBuffer>,
}

/// Idle buffer and the frame it became idle in.
struct IdleBuffer {
  buffer: wgpu::Buffer,
  since: u64,
}

impl IdleReadbacks {
  /// Takes an idle buffer of exactly `size` bytes, if there is one.
  pub(crate) fn take(&mut self, size: u64) -> Option<wgpu::Buffer> {
    let index: usize = self.buffers.iter().position(|idle| idle.buffer.size() == size)?;

    Some(self.buffers.swap_remove(index).buffer)
  }

  /// Adds an unmapped `buffer` with no pending copy.
  pub(crate) fn give(&mut self, buffer: wgpu::Buffer) {
    self.buffers.push(IdleBuffer {
      buffer,
      since: self.frame,
    });
  }

  /// Ends a frame and drops buffers that have been idle for at least `frames` frames.
  pub(crate) fn end_frame(&mut self, frames: u64) {
    self.frame += 1;

    let frame: u64 = self.frame;

    self.buffers.retain(|idle| frame - idle.since < frames);
  }

  /// Returns the number of idle buffers.
  #[cfg(test)]
  pub(crate) fn count(&self) -> usize {
    self.buffers.len()
  }
}
