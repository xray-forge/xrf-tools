use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use crate::loading::dispatch::load_priority::LoadPriority;
use crate::loading::dispatch::queued_loads::QueuedLoads;

/// The workers' queued loads, shared by those submitting them, the thread handing them to the pool and the loads
/// themselves as they finish; that thread waits on it while nothing can be handed over.
#[derive(Default)]
pub(crate) struct LoadQueue {
  loads: Mutex<QueuedLoads>,
  changed: Condvar,
}

impl LoadQueue {
  pub(crate) fn submit(&self, priority: LoadPriority, work: Box<dyn FnOnce() + Send>) {
    self.lock().push(priority, work);
    self.changed.notify_one();
  }

  /// Counts one load handed to the pool finished, so the next can be handed over.
  pub(crate) fn finish(&self) {
    self.lock().finish();
    self.changed.notify_one();
  }

  pub(crate) fn close(&self) {
    self.lock().close();
    self.changed.notify_one();
  }

  /// Waits for the next load to hand to the pool, while fewer than `bound` are in flight; none once closed.
  pub(crate) fn wait_next(&self, bound: usize) -> Option<Box<dyn FnOnce() + Send>> {
    let mut loads: MutexGuard<'_, QueuedLoads> = self.lock();

    loop {
      if loads.is_closed() {
        return None;
      }

      if let Some(work) = loads.pop(bound) {
        return Some(work);
      }

      loads = self.changed.wait(loads).unwrap_or_else(PoisonError::into_inner);
    }
  }

  fn lock(&self) -> MutexGuard<'_, QueuedLoads> {
    self.loads.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
