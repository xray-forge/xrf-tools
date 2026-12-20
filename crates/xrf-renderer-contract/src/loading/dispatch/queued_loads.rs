use std::collections::BinaryHeap;

use crate::loading::dispatch::load_priority::LoadPriority;
use crate::loading::dispatch::queued_load::QueuedLoad;

/// The workers' loads waiting to be handed to the pool, and how many it was handed that have not finished.
#[derive(Default)]
pub(crate) struct QueuedLoads {
  waiting: BinaryHeap<QueuedLoad>,
  submitted: u64,
  in_flight: usize,
  is_closed: bool,
}

impl QueuedLoads {
  pub(crate) fn push(&mut self, priority: LoadPriority, work: Box<dyn FnOnce() + Send>) {
    self.waiting.push(QueuedLoad {
      priority,
      sequence: self.submitted,
      work,
    });
    self.submitted += 1;
  }

  /// The next load to hand to the pool, counted in flight, while fewer than `bound` are; none else.
  pub(crate) fn pop(&mut self, bound: usize) -> Option<Box<dyn FnOnce() + Send>> {
    if self.in_flight >= bound {
      return None;
    }

    let load: QueuedLoad = self.waiting.pop()?;

    self.in_flight += 1;

    Some(load.work)
  }

  /// Counts one load handed to the pool finished.
  pub(crate) fn finish(&mut self) {
    self.in_flight -= 1;
  }

  /// Lets go of the loads still waiting, which never run, and stops the dispatch.
  pub(crate) fn close(&mut self) {
    self.is_closed = true;
    self.waiting.clear();
  }

  pub(crate) fn is_closed(&self) -> bool {
    self.is_closed
  }
}
