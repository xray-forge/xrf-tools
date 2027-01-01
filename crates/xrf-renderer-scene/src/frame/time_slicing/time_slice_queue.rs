use xrf_collections::VecDeque;

use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;

/// Queue of streamed items waiting to be taken, with the frames waited since the last item was taken.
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

  /// Takes the first item whatever the budget and resets the wait.
  pub(crate) fn pop(&mut self) -> Option<T> {
    self.waited = 0;

    self.items.pop_front()
  }

  /// Takes the next item while `slice` lasts, so the frame may exceed it by one item. Resets the wait.
  pub(crate) fn pop_within(&mut self, slice: &TimeSlice) -> Option<T> {
    if slice.is_over() { None } else { self.pop() }
  }

  /// Offers the first `most` items to `scheduler`, described by `describe`, and grants them in a round of their own.
  ///
  /// Returns the granted items in order; the others keep their places.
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
