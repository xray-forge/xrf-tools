use std::sync::Weak;

use crate::dispatch::load_queue::LoadQueue;
use crate::dispatch::staging_reservation::StagingReservation;

/// Budget of bytes that loads may hold staged for the GPU at once.
///
/// A load reserves the bytes of its staging buffers until the reservation drops, once their copies are recorded. Loads
/// launched with `LoadWorkers::launch_staged` wait in the queue while the reserved bytes reach the budget. A load's
/// size is known only once it staged, so the total can exceed the budget by the staging loads in flight.
///
/// The queue is held weakly, so a load carrying the budget does not keep it alive.
#[derive(Clone)]
pub struct StagingBudget {
  queue: Weak<LoadQueue>,
}

impl StagingBudget {
  pub(crate) fn new(queue: Weak<LoadQueue>) -> Self {
    Self { queue }
  }

  /// Reserves `bytes` until the reservation drops, even over the budget, since they are staged already.
  pub fn reserve(&self, bytes: u64) -> StagingReservation {
    if let Some(queue) = self.queue.upgrade() {
      queue.reserve_staging(bytes);
    }

    StagingReservation::new(Weak::clone(&self.queue), bytes)
  }
}
