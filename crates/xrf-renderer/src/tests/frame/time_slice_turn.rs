use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;

static PASSES: [&str; 1] = ["job draw"];

/// A frame of `budget` milliseconds the turn offers sixteen parts of 0.1 ms each in, four at least once past two
/// frames: answers those it took.
fn take_frame(scheduler: &mut TimeSliceScheduler, turn: &mut TimeSliceTurn, budget: f32) -> u32 {
  scheduler.begin(budget, &[], &[]);
  turn.offer(
    scheduler,
    TimeSliceJob::new_waiting(&PASSES, 1.6, 1.0, 2).in_parts(16, 4),
  );
  scheduler.grant();

  turn.take(scheduler)
}

#[test]
fn waits_until_granted_its_job_s_least() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();

  // Nothing fits, then fewer parts than its least: both leave it waiting, so it is forced its least on time.
  assert_eq!(take_frame(&mut scheduler, &mut turn, 0.05), 0);
  assert_eq!(turn.get_waited(), 1);
  assert_eq!(take_frame(&mut scheduler, &mut turn, 0.25), 2);
  assert_eq!(turn.get_waited(), 2);
  assert_eq!(take_frame(&mut scheduler, &mut turn, 0.05), 4);
  assert_eq!(turn.get_waited(), 0);
}

#[test]
fn starts_its_wait_afresh_after_a_rest() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();

  take_frame(&mut scheduler, &mut turn, 0.05);
  turn.rest();

  assert_eq!(turn.get_waited(), 0);
  assert_eq!(turn.take(&scheduler), 0, "it offered nothing");
  assert_eq!(turn.get_waited(), 0);
}

#[test]
fn counts_no_wait_for_an_offer_its_view_left_undrawn() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();

  scheduler.begin(0.05, &[], &[]);
  turn.offer(&mut scheduler, TimeSliceJob::new_waiting(&PASSES, 1.6, 1.0, 2));
  scheduler.grant();
  scheduler.begin(0.05, &[], &[]);

  assert_eq!(turn.take(&scheduler), 0);
  assert_eq!(turn.get_waited(), 0);
}

// A grant its owner could not draw, the frame having no room left, is owed: the next offer is granted at once on a
// frame with no time to spare, where one not owed waits.
#[test]
fn draws_at_once_the_next_frame_a_grant_it_deferred() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();
  let mut frame = |turn: &mut TimeSliceTurn, budget: f32| {
    scheduler.begin(budget, &[], &[]);
    turn.offer(&mut scheduler, TimeSliceJob::new_waiting(&PASSES, 1.0, 1.0, 4));
    scheduler.grant();

    turn.take(&scheduler)
  };

  assert_eq!(frame(&mut turn, 0.0), 0, "it waits");
  assert_eq!(frame(&mut turn, 100.0), 1);

  turn.defer();

  assert_eq!(frame(&mut turn, 0.0), 1, "owed");
  assert_eq!(frame(&mut turn, 0.0), 0, "paid");
}
