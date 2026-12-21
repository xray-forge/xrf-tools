use std::sync::Weak;

use crate::dispatch::load_queue::LoadQueue;
use crate::dispatch::staging_reservation::StagingReservation;

/// The bytes the workers' loads may hold staged for the GPU at once (`LoadWorkers::get_staging_budget`), as engines
/// bound their upload heaps: a load that stages reserves what its staging buffers hold (`reserve`) until whoever records
/// their copies drops the reservation, and loads launched as staging (`LoadWorkers::launch_staged`) wait in the queue,
/// never in the pool, while the bytes reserved reach the budget. A staging load's bytes are known only once it staged,
/// so the bytes staged at once pass the budget by at most those of the staging loads in flight.
///
/// It holds the queue weakly, so a load carrying it keeps no queue alive.
#[derive(Clone)]
pub struct StagingBudget {
  queue: Weak<LoadQueue>,
}

impl StagingBudget {
  pub(crate) fn new(queue: Weak<LoadQueue>) -> Self {
    Self { queue }
  }

  /// Reserves `bytes` staged until the reservation drops, however full the budget is, as they are staged already.
  pub fn reserve(&self, bytes: u64) -> StagingReservation {
    if let Some(queue) = self.queue.upgrade() {
      queue.reserve_staging(bytes);
    }

    StagingReservation::new(Weak::clone(&self.queue), bytes)
  }
}
