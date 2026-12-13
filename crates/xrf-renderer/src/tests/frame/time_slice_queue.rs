use std::time::Duration;

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_queue::TimeSliceQueue;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

static PASSES: [&str; 1] = ["item add"];

/// A frame of `budget` milliseconds: the items it takes of the first three, each costing tenths of one by its number.
fn take_frame(scheduler: &mut TimeSliceScheduler, queue: &mut TimeSliceQueue<u32>, budget: f32) -> Vec<u32> {
  scheduler.begin(budget, &[], &[]);

  queue.take_granted(scheduler, 3, |item| {
    TimeSliceJob::new_waiting(&PASSES, 0.1, *item as f32, 1)
  })
}

#[test]
fn takes_what_fits_and_keeps_the_rest_in_order() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut queue: TimeSliceQueue<u32> = TimeSliceQueue::new();

  for item in [1, 9, 2, 1] {
    queue.push(item);
  }

  // The fourth would fit, but is not offered yet.
  assert_eq!(take_frame(&mut scheduler, &mut queue, 0.45), [1, 2]);
  assert_eq!(queue.iter().copied().collect::<Vec<u32>>(), [9, 1]);

  // The large one waited its frame, so it goes over the budget.
  assert_eq!(take_frame(&mut scheduler, &mut queue, 0.45), [9]);
  assert_eq!(take_frame(&mut scheduler, &mut queue, 0.45), [1]);
  assert_eq!(queue.iter().count(), 0);
}

#[test]
fn takes_within_a_slice_at_least_the_first_and_keeps_the_rest_in_order() {
  let mut queue: TimeSliceQueue<u32> = TimeSliceQueue::new();
  let mut taken: Vec<u32> = Vec::new();

  for item in [1, 2, 3] {
    queue.push(item);
  }

  // Each costs more than the slice, so a frame takes one alone.
  queue.take_within(Duration::from_millis(1), |item| {
    std::thread::sleep(Duration::from_millis(2));
    taken.push(item);
  });

  assert_eq!(taken, [1]);
  assert_eq!(queue.iter().copied().collect::<Vec<u32>>(), [2, 3]);

  queue.take_within(Duration::from_secs(10), |item| taken.push(item));

  assert_eq!(taken, [1, 2, 3], "all that fit are taken");
  assert_eq!(queue.iter().count(), 0);
}
