use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::queued_load::QueuedLoad;
use crate::dispatch::queued_loads::QueuedLoads;
use crate::handle::load_handle_state::LoadHandleState;

/// The workers' queued loads, shared by those submitting them, the thread handing them to the pool, the loads
/// themselves as they finish and the handles they go under; that thread waits on it while nothing can be handed over.
///
/// No load is dropped under its lock: settling a dropped load's node runs continuations, which queue loads of their
/// own, and a dropped load may own a handle whose release reaches the queue.
#[derive(Default)]
pub(crate) struct LoadQueue {
  loads: Mutex<QueuedLoads>,
  changed: Condvar,
  /// Whether a handle's priority changed, or a handle was released, since the loads were last keyed.
  is_rekey_due: AtomicBool,
}

impl LoadQueue {
  pub(crate) fn submit(
    &self,
    handle: Arc<LoadHandleState>,
    priority: LoadPriority,
    is_droppable: bool,
    work: Box<dyn FnOnce() + Send>,
  ) {
    self.lock().push(handle, priority, is_droppable, work);
    self.changed.notify_one();
  }

  /// Counts one load handed to the pool finished, so the next can be handed over.
  pub(crate) fn finish(&self) {
    self.lock().finish();
    self.changed.notify_one();
  }

  pub(crate) fn close(&self) {
    let left: Vec<QueuedLoad> = self.lock().close();

    self.changed.notify_one();
    drop(left);
  }

  /// Has the loads keyed again by their handles' priorities before the next is handed over, those of released handles
  /// taken out.
  pub(crate) fn rekey(&self) {
    let _loads: MutexGuard<'_, QueuedLoads> = self.lock();

    self.is_rekey_due.store(true, Ordering::Release);
    self.changed.notify_one();
  }

  /// Waits for the next load to hand to the pool, while fewer than `bound` are in flight; none once closed.
  pub(crate) fn wait_next(&self, bound: usize) -> Option<QueuedLoad> {
    let mut loads: MutexGuard<'_, QueuedLoads> = self.lock();

    loop {
      if loads.is_closed() {
        return None;
      }

      if self.is_rekey_due.swap(false, Ordering::AcqRel) {
        loads.rekey();
      }

      let next: Option<QueuedLoad> = loads.pop(bound);
      let dropped: Vec<QueuedLoad> = loads.take_dropped();

      if !dropped.is_empty() {
        drop(loads);
        drop(dropped);

        if next.is_some() {
          return next;
        }

        loads = self.lock();

        continue;
      }

      if next.is_some() {
        return next;
      }

      loads = self.changed.wait(loads).unwrap_or_else(PoisonError::into_inner);
    }
  }

  fn lock(&self) -> MutexGuard<'_, QueuedLoads> {
    self.loads.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
