use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::queued_load::QueuedLoad;
use crate::dispatch::queued_loads::QueuedLoads;
use crate::handle::load_handle_state::LoadHandleState;

/// Queued loads of the workers, shared by the submitters, the dispatcher thread, the running loads and their handles.
///
/// No load is dropped under the lock: settling a dropped load's node runs continuations, which queue loads, and a
/// dropped load may own a handle whose release reaches the queue.
pub(crate) struct LoadQueue {
  loads: Mutex<QueuedLoads>,
  changed: Condvar,
  /// Whether a handle changed priority or was released since the loads were last keyed.
  is_rekey_due: AtomicBool,
}

impl LoadQueue {
  /// Creates a queue that holds back staging loads while `staging_budget` bytes are staged.
  pub(crate) fn new(staging_budget: u64) -> Self {
    Self {
      loads: Mutex::new(QueuedLoads::new(staging_budget)),
      changed: Condvar::new(),
      is_rekey_due: AtomicBool::new(false),
    }
  }

  pub(crate) fn submit(
    &self,
    handle: Arc<LoadHandleState>,
    priority: LoadPriority,
    is_droppable: bool,
    is_staging: bool,
    work: Box<dyn FnOnce() + Send>,
  ) {
    self.lock().push(handle, priority, is_droppable, is_staging, work);
    self.changed.notify_one();
  }

  /// Adds `bytes` to the staged total.
  pub(crate) fn reserve_staging(&self, bytes: u64) {
    self.lock().reserve_staging(bytes);
  }

  /// Takes `bytes` off the staged total, which may let a staging load be handed over.
  pub(crate) fn release_staging(&self, bytes: u64) {
    self.lock().release_staging(bytes);
    self.changed.notify_one();
  }

  /// Marks one load in flight as finished, so the next can be handed over.
  pub(crate) fn finish(&self) {
    self.lock().finish();
    self.changed.notify_one();
  }

  pub(crate) fn close(&self) {
    let left: Vec<QueuedLoad> = self.lock().close();

    self.changed.notify_one();
    drop(left);
  }

  /// Requests that loads be keyed again by handle priority, and those of released handles removed, before the next
  /// handover.
  pub(crate) fn rekey(&self) {
    let _loads: MutexGuard<'_, QueuedLoads> = self.lock();

    self.is_rekey_due.store(true, Ordering::Release);
    self.changed.notify_one();
  }

  /// Waits for the next load to hand to the pool while fewer than `bound` are in flight; `None` once closed.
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
