use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_core::GraphTaggedTime;

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::view::view_id::ViewId;

static PASSES: [&str; 2] = ["job cull", "job draw"];
static OTHER: [&str; 1] = ["other draw"];

fn waiting(cost: f32, wait_most: u32) -> TimeSliceJob {
  TimeSliceJob::new_waiting(&PASSES, cost, 1.0, wait_most)
}

#[test]
fn grants_what_must_draw_whatever_the_budget() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);

  let tickets: Vec<TimeSliceTicket> = (0..3)
    .map(|_| scheduler.offer(TimeSliceJob::new_now(&PASSES, 1.0, 1.0)))
    .collect();

  scheduler.grant();

  assert!(tickets.iter().all(|ticket| scheduler.is_granted(*ticket)));
  assert_eq!(scheduler.get_spent(), (0.0, 3.0));
}

#[test]
fn grants_the_most_urgent_within_the_budget() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);

  let relaxed: TimeSliceTicket = scheduler.offer_waited(waiting(0.3, 8), 0);
  let urgent: TimeSliceTicket = scheduler.offer_waited(waiting(0.3, 4), 2);
  let small: TimeSliceTicket = scheduler.offer_waited(waiting(0.1, 8), 0);

  scheduler.grant();

  assert!(scheduler.is_granted(urgent));
  assert!(!scheduler.is_granted(relaxed));
  assert!(scheduler.is_granted(small));
}

#[test]
fn grants_as_many_parts_of_a_job_as_fit_what_is_left_of_the_budget() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);

  // 0.2 of the budget to a whole job, then 0.3 left for parts of 0.1 each.
  let whole: TimeSliceTicket = scheduler.offer_waited(waiting(0.2, 4), 3);
  let parted: TimeSliceTicket = scheduler.offer_waited(waiting(1.6, 4).in_parts(16, 4), 0);
  let after: TimeSliceTicket = scheduler.offer_waited(waiting(0.05, 8), 0);

  scheduler.grant();

  assert!(scheduler.is_granted(whole));
  assert_eq!(scheduler.get_granted_parts(parted), 3);
  assert!(!scheduler.is_granted(after));
  assert!((scheduler.get_spent().0 - 0.5).abs() < 1e-5);
}

#[test]
fn grants_a_job_in_parts_none_where_not_one_part_fits_until_its_deadline() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.05, &[], &[]);

  let early: TimeSliceTicket = scheduler.offer_waited(waiting(1.6, 2).in_parts(16, 4), 1);

  scheduler.grant();

  assert!(!scheduler.is_granted(early));

  // Past its wait it takes its least, the pace whole bands would keep, though none fit.
  scheduler.begin(0.05, &[], &[]);

  let overdue: TimeSliceTicket = scheduler.offer_waited(waiting(1.6, 2).in_parts(16, 4), 2);

  scheduler.grant();

  assert_eq!(scheduler.get_granted_parts(overdue), 4);

  // And more where more fit.
  scheduler.begin(0.75, &[], &[]);

  let roomy: TimeSliceTicket = scheduler.offer_waited(waiting(1.6, 2).in_parts(16, 4), 2);

  scheduler.grant();

  assert_eq!(scheduler.get_granted_parts(roomy), 7);
}

#[test]
fn learns_a_job_in_parts_by_the_units_its_parts_drew() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let job = || TimeSliceJob::new_waiting(&OTHER, 0.01, 16.0, 4).in_parts(16, 4);

  scheduler.begin(0.04, &[], &[]);
  scheduler.offer(job());
  scheduler.grant();

  let frame: u64 = scheduler.get_frame();
  // Four parts of a unit each drew in 0.2 ms: 0.05 a unit, though the seed said 0.01.
  let times: Vec<GraphTaggedTime> = vec![GraphTaggedTime {
    tag: frame,
    passes: vec!["other draw"],
    gpu_time: 0.2,
  }];

  scheduler.begin(0.5, &times, &[]);

  assert!((scheduler.get_cost(&job()) - 0.8).abs() < 1e-5);
}

#[test]
fn takes_one_overdue_job_past_the_budget() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.0, &[], &[]);

  let late: TimeSliceTicket = scheduler.offer_waited(waiting(1.0, 4), 4);
  let later: TimeSliceTicket = scheduler.offer_waited(waiting(1.0, 4), 9);
  let waiting_job: TimeSliceTicket = scheduler.offer_waited(waiting(1.0, 4), 1);

  scheduler.grant();

  assert!(scheduler.is_granted(later));
  assert!(!scheduler.is_granted(late));
  assert!(!scheduler.is_granted(waiting_job));
}

#[test]
fn defers_a_job_just_at_its_deadline_off_a_frame_what_must_draw_spent() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);
  scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.8, 1.0));

  let due: TimeSliceTicket = scheduler.offer_waited(waiting(0.8, 2), 2);

  scheduler.grant();

  assert!(!scheduler.is_granted(due));
}

#[test]
fn forces_a_job_a_frame_past_its_deadline_whatever_the_frame_carries() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);
  scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.8, 1.0));

  let late: TimeSliceTicket = scheduler.offer_waited(waiting(0.8, 2), 3);

  scheduler.grant();

  assert!(scheduler.is_granted(late));
}

#[test]
fn steps_a_late_job_off_the_large_draw_it_met() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();
  let mut drawn: Vec<u32> = Vec::new();

  // A must-draw every fourth frame, and an over-budget job that may wait two frames: the second lands when due,
  // or a frame later where the first lands then.
  for frame in 0..24 {
    scheduler.begin(0.5, &[], &[]);

    if frame % 4 == 0 {
      scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.8, 1.0));
    }

    turn.offer(&mut scheduler, waiting(0.8, 2));
    scheduler.grant();

    if turn.take(&scheduler) > 0 {
      drawn.push(frame);
    }
  }

  assert!(drawn.iter().all(|frame| frame % 4 != 0), "{drawn:?}");
  assert!(drawn.windows(2).all(|pair| pair[1] - pair[0] <= 4), "{drawn:?}");
}

// Three draws that must be done two frames on take this frame and the two after it, one each; two need only those two.
#[test]
fn starts_a_draw_early_only_where_hard_deadlines_crowd() {
  let granted = |deadlines: &[Option<u32>]| {
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

    scheduler.begin(0.5, &[], &[]);
    // What must draw spends the budget, so nothing is granted for fitting it.
    scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.6, 1.0));

    let tickets: Vec<TimeSliceTicket> = deadlines
      .iter()
      .map(|deadline| scheduler.offer(waiting(0.4, 4).with_hard_deadline(*deadline)))
      .collect();

    scheduler.grant();

    tickets
      .into_iter()
      .map(|ticket| scheduler.is_granted(ticket))
      .collect::<Vec<bool>>()
  };

  assert_eq!(granted(&[Some(2), Some(2), Some(2)]), [true, false, false]);
  assert_eq!(granted(&[Some(2), Some(2)]), [false, false]);
  assert_eq!(
    granted(&[Some(2), Some(1), Some(1)]),
    [false, true, false],
    "the nearest first"
  );
  assert_eq!(granted(&[Some(1)]), [false], "one alone waits for its own");
  assert_eq!(
    granted(&[None, None, None]),
    [false, false, false],
    "none that may be late"
  );
}

#[test]
fn takes_a_crowded_hard_deadline_before_an_overdue_job() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.0, &[], &[]);

  let late: TimeSliceTicket = scheduler.offer_waited(waiting(0.1, 4), 9);
  let first: TimeSliceTicket = scheduler.offer(waiting(1.0, 4).with_hard_deadline(Some(1)));
  let second: TimeSliceTicket = scheduler.offer(waiting(1.0, 4).with_hard_deadline(Some(1)));

  scheduler.grant();

  assert!(scheduler.is_granted(first));
  assert!(!scheduler.is_granted(second));
  assert!(!scheduler.is_granted(late));
}

#[test]
fn withdraws_what_a_view_offered() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(1.0, &[], &[]);

  let streamed: TimeSliceTicket = scheduler.offer(TimeSliceJob::new_now(&PASSES, 0.1, 1.0));

  scheduler.set_owner(TimeSliceOwner::View(ViewId::Own(RenderViewportId(0))));

  let drawn: TimeSliceTicket = scheduler.offer(TimeSliceJob::new_now(&PASSES, 0.1, 1.0));

  scheduler.set_owner(TimeSliceOwner::View(ViewId::Capture(RenderViewportId(0))));

  let withdrawn: TimeSliceTicket = scheduler.offer(TimeSliceJob::new_now(&PASSES, 0.1, 1.0));

  scheduler.withdraw(TimeSliceOwner::View(ViewId::Capture(RenderViewportId(0))));
  scheduler.grant();

  // The scenes' own offers stand apart from every view's, and a viewport's own view from its capture's.
  assert!(scheduler.is_granted(streamed));
  assert!(scheduler.is_granted(drawn));
  assert!(!scheduler.is_granted(withdrawn));
}

#[test]
fn answers_only_this_frame_s_tickets() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(1.0, &[], &[]);

  let ticket: TimeSliceTicket = scheduler.offer(TimeSliceJob::new_now(&PASSES, 0.1, 1.0));

  scheduler.grant();
  assert!(scheduler.is_granted(ticket));

  scheduler.begin(1.0, &[], &[]);
  scheduler.offer(TimeSliceJob::new_now(&PASSES, 0.1, 1.0));
  scheduler.grant();
  assert!(!scheduler.is_granted(ticket));
}

#[test]
fn learns_a_job_s_cost_from_its_passes() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let job: TimeSliceJob = TimeSliceJob::new_now(&PASSES, 0.001, 100.0);

  scheduler.begin(1.0, &[], &[]);

  let frame: u64 = scheduler.get_frame();

  scheduler.offer(job);
  scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.5, 1.0));
  scheduler.grant();
  assert!((scheduler.get_cost(&job) - 0.1).abs() < 1e-6);

  let time = |passes: &[&'static str], gpu_time: f32| GraphTaggedTime {
    tag: frame,
    passes: passes.to_vec(),
    gpu_time,
  };

  // The job's own passes, merged or not, count; one merged with another job's does not, nor one whose own name only
  // reads like the job's merged.
  scheduler.begin(
    1.0,
    &[
      time(&["job cull"], 0.2),
      time(&["job draw"], 0.6),
      time(&["job draw", "other draw"], 5.0),
      time(&["job cull + job draw"], 7.0),
    ],
    &[],
  );

  assert!((scheduler.get_cost(&job) - 0.8).abs() < 1e-6);
}

#[test]
fn shares_a_frame_s_budget_across_rounds() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);

  let streamed: TimeSliceTicket = scheduler.offer(waiting(0.4, 8));

  scheduler.grant();

  let drawn: TimeSliceTicket = scheduler.offer(waiting(0.2, 8));
  let small: TimeSliceTicket = scheduler.offer(waiting(0.1, 8));

  scheduler.grant();

  // The first round spent 0.4 of 0.5; the second fits only what is left.
  assert!(scheduler.is_granted(streamed));
  assert!(!scheduler.is_granted(drawn));
  assert!(scheduler.is_granted(small));
}

#[test]
fn takes_one_job_over_the_budget_across_rounds() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);

  let late: TimeSliceTicket = scheduler.offer_waited(waiting(0.6, 4), 4);

  scheduler.grant();

  let later: TimeSliceTicket = scheduler.offer_waited(waiting(1.0, 4), 9);

  scheduler.grant();

  assert!(scheduler.is_granted(late));
  assert!(!scheduler.is_granted(later));
}

#[test]
fn spends_the_budget_on_what_must_draw_first() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();

  scheduler.begin(0.5, &[], &[]);
  scheduler.offer(TimeSliceJob::new_now(&OTHER, 0.3, 1.0));

  let large: TimeSliceTicket = scheduler.offer_waited(waiting(0.3, 8), 0);
  let small: TimeSliceTicket = scheduler.offer_waited(waiting(0.1, 8), 0);

  scheduler.grant();

  assert!(!scheduler.is_granted(large));
  assert!(scheduler.is_granted(small));
}

#[test]
fn fits_a_job_s_cost_to_the_frames_gpu_times() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  // Seeded at a tenth of a millisecond, it costs half a millisecond over a 5 ms frame, every third frame.
  let job: TimeSliceJob = waiting(0.1, 2);
  let mut spans: Vec<FrameSpan> = Vec::new();

  for frame in 0..600 {
    scheduler.begin(1.0, &[], &spans);
    spans.clear();

    let tag: u64 = scheduler.get_frame();
    let is_drawn: bool = frame % 3 == 0;

    if is_drawn {
      scheduler.offer(job);
    }

    scheduler.grant();
    spans.push(FrameSpan {
      tag,
      gpu: 5.0 + if is_drawn { 0.5 } else { 0.0 },
      render_latency: None,
    });
  }

  assert!(
    (scheduler.get_cost(&job) - 0.5).abs() < 0.05,
    "{}",
    scheduler.get_cost(&job)
  );
}

// A level streaming holds an upload past its deadline in every frame's first round, each small enough for the budget; a
// large draw past its own is still forced the frame it comes to it.
#[test]
fn forces_a_late_draw_while_late_uploads_fit_the_budget() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut turn: TimeSliceTurn = TimeSliceTurn::default();
  let mut waits: Vec<u32> = Vec::new();

  for _ in 0..24 {
    scheduler.begin(0.5, &[], &[]);

    let uploaded: TimeSliceTicket = scheduler.offer_waited(TimeSliceJob::new_waiting(&OTHER, 0.1, 1.0, 4), 5);

    scheduler.grant();
    assert!(scheduler.is_granted(uploaded));

    waits.push(turn.get_waited());
    turn.offer(&mut scheduler, waiting(1.0, 2));
    scheduler.grant();
    turn.take(&scheduler);
  }

  assert!(waits.iter().all(|waited| *waited <= 2), "{waits:?}");
}

#[test]
fn settles_a_grant_to_the_units_drawn() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let job = || TimeSliceJob::new_waiting(&OTHER, 0.01, 16.0, 4).in_parts(16, 1);

  scheduler.begin(0.04, &[], &[]);

  let ticket: TimeSliceTicket = scheduler.offer(job());

  scheduler.grant();
  assert_eq!(scheduler.get_granted_parts(ticket), 4);

  // Granted four units, it drew ten in 0.5 ms: its spend and the cost it learns follow the ten.
  scheduler.settle(ticket, 10.0);
  assert!((scheduler.get_spent().0 - 0.1).abs() < 1e-6);

  let times: Vec<GraphTaggedTime> = vec![GraphTaggedTime {
    tag: scheduler.get_frame(),
    passes: vec!["other draw"],
    gpu_time: 0.5,
  }];

  scheduler.begin(0.5, &times, &[]);
  assert!((scheduler.get_cost(&job()) - 0.8).abs() < 1e-5);
}
