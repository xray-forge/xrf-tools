use std::sync::Arc;

use xrf_collections::BinaryHeap;

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::queued_load::QueuedLoad;
use crate::handle::load_handle_state::LoadHandleState;

/// Waiting loads, the count of loads in flight, and the staged bytes that hold back staging loads.
///
/// Loads of released handles are collected in `dropped`, for the dispatcher to drop outside the queue's lock, as
/// dropping one may queue another.
pub(crate) struct QueuedLoads {
  waiting: BinaryHeap<QueuedLoad>,
  /// Staging loads, handed over in the same order as the rest while the staged bytes are below the budget.
  staging: BinaryHeap<QueuedLoad>,
  dropped: Vec<QueuedLoad>,
  submitted: u64,
  in_flight: usize,
  /// Bytes currently reserved as staged.
  staged: u64,
  staging_budget: u64,
  is_closed: bool,
}

impl QueuedLoads {
  pub(crate) fn new(staging_budget: u64) -> Self {
    Self {
      waiting: BinaryHeap::new(),
      staging: BinaryHeap::new(),
      dropped: Vec::new(),
      submitted: 0,
      in_flight: 0,
      staged: 0,
      staging_budget,
      is_closed: false,
    }
  }

  /// Queues `work` by its handle's current priority and its class.
  ///
  /// `is_droppable` lets the handle's release drop it, and `is_staging` holds it back while the staged bytes reach the
  /// budget.
  pub(crate) fn push(
    &mut self,
    handle: Arc<LoadHandleState>,
    priority: LoadPriority,
    is_droppable: bool,
    is_staging: bool,
    work: Box<dyn FnOnce() + Send>,
  ) {
    let heap: &mut BinaryHeap<QueuedLoad> = match is_staging {
      true => &mut self.staging,
      false => &mut self.waiting,
    };

    heap.push(QueuedLoad {
      streaming: handle.get_priority(),
      handle,
      priority,
      is_droppable,
      sequence: self.submitted,
      work,
    });
    self.submitted += 1;
  }

  /// Returns the next load to hand to the pool and counts it in flight, or `None` once `bound` loads are.
  ///
  /// A staging load is returned only while the staged bytes are below the budget. Loads dropped by their handle's
  /// release are set aside on the way.
  pub(crate) fn pop(&mut self, bound: usize) -> Option<QueuedLoad> {
    if self.in_flight >= bound {
      return None;
    }

    let is_staging_open: bool = self.staged < self.staging_budget;

    loop {
      let staging: Option<&QueuedLoad> = self.staging.peek().filter(|_| is_staging_open);
      let load: QueuedLoad = match (self.waiting.peek(), staging) {
        (None, None) => return None,
        (Some(waiting), Some(staging)) if waiting > staging => self.waiting.pop()?,
        (Some(_), None) => self.waiting.pop()?,
        (_, Some(_)) => self.staging.pop()?,
      };

      if load.is_dropped() {
        self.dropped.push(load);

        continue;
      }

      self.in_flight += 1;

      return Some(load);
    }
  }

  /// Keys every waiting load by its handle's current priority and sets aside those dropped by a release.
  pub(crate) fn rekey(&mut self) {
    for heap in [&mut self.waiting, &mut self.staging] {
      let (dropped, kept): (Vec<QueuedLoad>, Vec<QueuedLoad>) = std::mem::take(heap)
        .into_vec()
        .into_iter()
        .partition(QueuedLoad::is_dropped);

      self.dropped.extend(dropped);
      *heap = kept
        .into_iter()
        .map(|mut load| {
          load.streaming = load.handle.get_priority();
          load
        })
        .collect();
    }
  }

  /// Adds `bytes` to the staged total.
  pub(crate) fn reserve_staging(&mut self, bytes: u64) {
    self.staged += bytes;
  }

  /// Takes `bytes` off the staged total.
  pub(crate) fn release_staging(&mut self, bytes: u64) {
    self.staged = self.staged.saturating_sub(bytes);
  }

  /// Takes the loads set aside since the last call, for the caller to drop.
  pub(crate) fn take_dropped(&mut self) -> Vec<QueuedLoad> {
    std::mem::take(&mut self.dropped)
  }

  /// Marks one load in flight as finished.
  pub(crate) fn finish(&mut self) {
    self.in_flight -= 1;
  }

  /// Closes the queue and returns the loads still waiting, which never run, for the caller to drop.
  pub(crate) fn close(&mut self) -> Vec<QueuedLoad> {
    self.is_closed = true;

    let mut left: Vec<QueuedLoad> = std::mem::take(&mut self.waiting).into_vec();

    left.append(&mut std::mem::take(&mut self.staging).into_vec());
    left.append(&mut self.dropped);

    left
  }

  pub(crate) fn is_closed(&self) -> bool {
    self.is_closed
  }
}
