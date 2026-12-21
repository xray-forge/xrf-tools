use std::sync::Weak;

use crate::dispatch::load_queue::LoadQueue;

/// Bytes a load holds staged against its workers' budget (`StagingBudget::reserve`), given back as it drops: kept with
/// the staging buffers it counts until their copies are recorded.
#[must_use = "the bytes are given back as soon as it drops"]
pub struct StagingReservation {
  queue: Weak<LoadQueue>,
  bytes: u64,
}

impl StagingReservation {
  pub(crate) fn new(queue: Weak<LoadQueue>, bytes: u64) -> Self {
    Self { queue, bytes }
  }

  /// The bytes it holds.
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
