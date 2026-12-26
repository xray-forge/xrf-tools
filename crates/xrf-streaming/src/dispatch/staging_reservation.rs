use std::sync::Weak;

use crate::dispatch::load_queue::LoadQueue;

/// Staged bytes of one load counted against the budget, given back on drop.
///
/// Keep it with the staging buffers until their copies are recorded.
#[must_use = "the bytes are given back as soon as it drops"]
pub struct StagingReservation {
  queue: Weak<LoadQueue>,
  bytes: u64,
}

impl StagingReservation {
  pub(crate) fn new(queue: Weak<LoadQueue>, bytes: u64) -> Self {
    Self { queue, bytes }
  }

  /// Returns the number of reserved bytes.
  pub fn get_bytes(&self) -> u64 {
    self.bytes
  }
}

impl Drop for StagingReservation {
  fn drop(&mut self) {
    if let Some(queue) = self.queue.upgrade() {
      queue.release_staging(self.bytes);
    }
  }
}
