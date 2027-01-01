use std::time::Duration;

use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_queue::TimeSliceQueue;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

static PASSES: [&str; 1] = ["item add"];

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

  // The large one waited its frame, so it exceeds the budget.
  assert_eq!(take_frame(&mut scheduler, &mut queue, 0.45), [9]);
  assert_eq!(take_frame(&mut scheduler, &mut queue, 0.45), [1]);
  assert_eq!(queue.iter().count(), 0);
}

#[test]
fn takes_in_order_while_a_slice_lasts_and_keeps_the_rest_in_order() {
  let mut queue: TimeSliceQueue<u32> = TimeSliceQueue::new();

  for item in [1, 2, 3] {
    queue.push(item);
  }

  let short: TimeSlice = TimeSlice::start(Duration::from_millis(50));

  assert_eq!(queue.pop_within(&short), Some(1));

  std::thread::sleep(Duration::from_millis(60));

  assert_eq!(queue.pop_within(&short), None, "the slice is over");

  let long: TimeSlice = TimeSlice::start(Duration::from_secs(10));

  assert_eq!(queue.pop_within(&long), Some(2));
  assert_eq!(queue.pop_within(&long), Some(3));
  assert_eq!(queue.pop_within(&long), None);
}
