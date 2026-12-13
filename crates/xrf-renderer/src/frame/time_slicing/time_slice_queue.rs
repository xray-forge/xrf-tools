use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;

/// Streamed items waiting to be taken in, in the order they came, and the frames they have waited: since all that were
/// offered were last taken.
#[derive(Debug)]
pub(crate) struct TimeSliceQueue<T> {
  items: VecDeque<T>,
  waited: u32,
}

impl<T> TimeSliceQueue<T> {
  pub(crate) fn new() -> Self {
    Self {
      items: VecDeque::new(),
      waited: 0,
    }
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
    self.items.iter()
  }

  pub(crate) fn push(&mut self, item: T) {
    self.items.push_back(item);
  }

  /// Keeps only the items `is_kept` holds for.
  pub(crate) fn retain(&mut self, is_kept: impl FnMut(&T) -> bool) {
    self.items.retain(is_kept);
  }

  /// Takes the first item whatever the budget, which ends the wait of those behind it.
  pub(crate) fn pop(&mut self) -> Option<T> {
    self.waited = 0;

    self.items.pop_front()
  }

  /// Hands items to `take` from the first until `slice` has passed since the call began. It takes at least one,
  /// whatever it costs, which ends the wait of those behind it. It stops after the item that passes the slice, so a
  /// call runs past the slice by one item at most. It bounds work by the render thread's time, for work the scheduler
  /// cannot weigh by the GPU's.
  pub(crate) fn take_within(&mut self, slice: Duration, mut take: impl FnMut(T)) {
    let started: Instant = Instant::now();

    while let Some(item) = self.pop() {
      take(item);

      if started.elapsed() >= slice {
        break;
      }
    }
  }

  /// Offers `scheduler` the first `most` items, each as `describe` says, and decides them in a round of their own:
  /// answers those granted in their order, the others keeping their places.
  pub(crate) fn take_granted(
    &mut self,
    scheduler: &mut TimeSliceScheduler,
    most: usize,
    describe: impl Fn(&T) -> TimeSliceJob,
  ) -> Vec<T> {
    if self.items.is_empty() {
      self.waited = 0;

      return Vec::new();
    }

    let later: VecDeque<T> = self.items.split_off(self.items.len().min(most));
    let tickets: Vec<TimeSliceTicket> = self
      .items
      .iter()
      .map(|item| scheduler.offer_waited(describe(item), self.waited))
      .collect();

    scheduler.grant();

    let mut granted: Vec<T> = Vec::new();

    for (item, ticket) in std::mem::take(&mut self.items).into_iter().zip(tickets) {
      if scheduler.is_granted(ticket) {
        granted.push(item);
      } else {
        self.items.push_back(item);
      }
    }

    self.waited = if self.items.is_empty() { 0 } else { self.waited + 1 };
    self.items.extend(later);

    granted
  }
}
