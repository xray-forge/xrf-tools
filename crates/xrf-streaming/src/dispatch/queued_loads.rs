use std::collections::BinaryHeap;
use std::sync::Arc;

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::queued_load::QueuedLoad;
use crate::handle::load_handle_state::LoadHandleState;

/// The workers' loads waiting to be handed to the pool, those that stage apart while the bytes staged reach their
/// budget (`StagingBudget`), how many it was handed that have not finished, and the loads of released handles taken out,
/// which the dispatch drops outside the queue's lock, as dropping one may queue another.
pub(crate) struct QueuedLoads {
  waiting: BinaryHeap<QueuedLoad>,
  /// The loads that stage, handed over in the same order as the rest while the staged bytes are within budget.
  staging: BinaryHeap<QueuedLoad>,
  dropped: Vec<QueuedLoad>,
  submitted: u64,
  in_flight: usize,
  /// Bytes reserved staged now, and the most at which loads that stage are still handed over.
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

  /// Queues `work` by its handle's priority now and its class; `is_droppable` lets the handle's release drop it, and
  /// `is_staging` holds it back while the staged bytes reach their budget.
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

  /// The next load to hand to the pool, counted in flight, while fewer than `bound` are; none else. One that stages
  /// comes only while the staged bytes are within their budget. A load its handle's release drops is taken out on the
  /// way.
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

  /// Keys every waiting load by its handle's priority now, taking out those their handles' release drops.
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

  /// Counts `bytes` more staged.
  pub(crate) fn reserve_staging(&mut self, bytes: u64) {
    self.staged += bytes;
  }

  /// Counts `bytes` staged given back.
  pub(crate) fn release_staging(&mut self, bytes: u64) {
    self.staged = self.staged.saturating_sub(bytes);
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

    left.append(&mut std::mem::take(&mut self.staging).into_vec());
    left.append(&mut self.dropped);

    left
  }

  pub(crate) fn is_closed(&self) -> bool {
    self.is_closed
  }
}

/// Queues with no staging budget, every load that stages handed over as any other.
impl Default for QueuedLoads {
  fn default() -> Self {
    Self::new(u64::MAX)
  }
}
