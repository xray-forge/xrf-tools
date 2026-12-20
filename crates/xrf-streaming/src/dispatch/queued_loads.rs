use std::collections::BinaryHeap;
use std::sync::Arc;

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::queued_load::QueuedLoad;
use crate::handle::load_handle_state::LoadHandleState;

/// The workers' loads waiting to be handed to the pool, how many it was handed that have not finished, and the loads of
/// released handles taken out, which the dispatch drops outside the queue's lock, as dropping one may queue another.
#[derive(Default)]
pub(crate) struct QueuedLoads {
  waiting: BinaryHeap<QueuedLoad>,
  dropped: Vec<QueuedLoad>,
  submitted: u64,
  in_flight: usize,
  is_closed: bool,
}

impl QueuedLoads {
  /// Queues `work` by its handle's priority now and its class; `is_droppable` lets the handle's release drop it.
  pub(crate) fn push(
    &mut self,
    handle: Arc<LoadHandleState>,
    priority: LoadPriority,
    is_droppable: bool,
    work: Box<dyn FnOnce() + Send>,
  ) {
    self.waiting.push(QueuedLoad {
      streaming: handle.get_priority(),
      handle,
      priority,
      is_droppable,
      sequence: self.submitted,
      work,
    });
    self.submitted += 1;
  }

  /// The next load to hand to the pool, counted in flight, while fewer than `bound` are; none else. A load its
  /// handle's release drops is taken out on the way.
  pub(crate) fn pop(&mut self, bound: usize) -> Option<QueuedLoad> {
    if self.in_flight >= bound {
      return None;
    }

    while let Some(load) = self.waiting.pop() {
      if load.is_dropped() {
        self.dropped.push(load);

        continue;
      }

      self.in_flight += 1;

      return Some(load);
    }

    None
  }

  /// Keys every waiting load by its handle's priority now, taking out those their handles' release drops.
  pub(crate) fn rekey(&mut self) {
    let (dropped, kept): (Vec<QueuedLoad>, Vec<QueuedLoad>) = std::mem::take(&mut self.waiting)
      .into_vec()
      .into_iter()
      .partition(QueuedLoad::is_dropped);

    self.dropped.extend(dropped);
    self.waiting = kept
      .into_iter()
      .map(|mut load| {
        load.streaming = load.handle.get_priority();
        load
      })
      .collect();
  }

  /// The loads taken out for their handles' release since the last call, for the caller to drop.
  pub(crate) fn take_dropped(&mut self) -> Vec<QueuedLoad> {
    std::mem::take(&mut self.dropped)
  }

  /// Counts one load handed to the pool finished.
  pub(crate) fn finish(&mut self) {
    self.in_flight -= 1;
  }

  /// Stops the dispatch, answering the loads still waiting, which never run, for the caller to drop.
  pub(crate) fn close(&mut self) -> Vec<QueuedLoad> {
    self.is_closed = true;

    let mut left: Vec<QueuedLoad> = std::mem::take(&mut self.waiting).into_vec();

    left.append(&mut self.dropped);

    left
  }

  pub(crate) fn is_closed(&self) -> bool {
    self.is_closed
  }
}
