use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::VecDeque;

use crate::snapshot::loop_event::LoopEvent;

/// One-off simulation events for presentation in tick order, such as steps, shots or objects going online.
///
/// Events are kept until taken and never dropped or merged, unlike frames, which are sampled.
#[derive(Debug)]
pub struct LoopEvents<E> {
  queue: Mutex<VecDeque<LoopEvent<E>>>,
}

impl<E> Default for LoopEvents<E> {
  fn default() -> Self {
    Self {
      queue: Mutex::new(VecDeque::new()),
    }
  }
}

impl<E> LoopEvents<E> {
  /// Appends the events of the step from `tick`, after `restores` loads, in order.
  pub fn push(&self, tick: u64, restores: u64, events: impl IntoIterator<Item = E>) {
    self
      .lock()
      .extend(events.into_iter().map(|event| LoopEvent { tick, restores, event }));
  }

  /// Takes every pending event, oldest first.
  pub fn take(&self) -> Vec<LoopEvent<E>> {
    self.lock().drain(..).collect()
  }

  fn lock(&self) -> MutexGuard<'_, VecDeque<LoopEvent<E>>> {
    self.queue.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
