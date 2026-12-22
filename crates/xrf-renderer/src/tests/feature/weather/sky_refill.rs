use crate::feature::weather::sky::prefilter::sky_refill::SkyRefill;
use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

/// Frames a budget of `budget` milliseconds over: the parts a refill fills in it, the probe filling the first mip or
/// not.
fn frame(
  refill: &mut SkyRefill,
  scheduler: &mut TimeSliceScheduler,
  budget: f32,
  is_probed: bool,
) -> Option<SkyRefillParts> {
  frame_completing(refill, scheduler, budget, (is_probed, false))
}

/// A frame as `frame`, the probe drawing the faces it held none of where `is_probe_completing`.
fn frame_completing(
  refill: &mut SkyRefill,
  scheduler: &mut TimeSliceScheduler,
  budget: f32,
  (is_probed, is_probe_completing): (bool, bool),
) -> Option<SkyRefillParts> {
  scheduler.begin(budget, &[], &[]);
  refill.begin_frame();
  refill.offer(scheduler, is_probed, is_probe_completing);
  scheduler.grant();
  refill.commit(scheduler);

  refill.get_drawn()
}

/// The one part of a refill whole.
const WHOLE: Option<SkyRefillParts> = Some(SkyRefillParts {
  first: 0,
  count: 1,
  is_cut: false,
});

#[test]
fn fills_a_new_cube_at_once_then_rests_before_it_fills_again() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut refill: SkyRefill = SkyRefill::default();

  assert_eq!(
    frame(&mut refill, &mut scheduler, 0.0, false),
    WHOLE,
    "whatever the budget"
  );

  let rested: usize = (0..100)
    .take_while(|_| frame(&mut refill, &mut scheduler, 100.0, false).is_none())
    .count();

  assert_eq!(rested, 4, "with all the budget it could want");
}

#[test]
fn fills_a_part_a_frame_whatever_the_budget_while_the_probe_fills_the_first_mip() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut refill: SkyRefill = SkyRefill::default();

  let parts = |first: u32, count: u32| {
    Some(SkyRefillParts {
      first,
      count,
      is_cut: true,
    })
  };

  assert_eq!(
    frame(&mut refill, &mut scheduler, 0.0, true),
    parts(0, SkyRefillParts::PARTS),
    "a new cube whole"
  );

  for first in (0..SkyRefillParts::PARTS).chain([0]) {
    assert_eq!(frame(&mut refill, &mut scheduler, 0.0, true), parts(first, 1));
  }
}

#[test]
fn fills_whole_again_at_once_after_a_fill_that_was_never_submitted() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut refill: SkyRefill = SkyRefill::default();

  frame(&mut refill, &mut scheduler, 0.0, false);
  refill.abandon_frame();

  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, false), WHOLE);

  // Nothing filled in the frame abandoned: what the cube holds stands.
  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, false), None);
  refill.abandon_frame();

  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, false), None);
}

// The lighting cut to another partway through a refill: the cube holds the sky of the one before in every mip, so it is
// filled whole that frame, whether or not the probe fills its first mip.
#[test]
fn fills_whole_again_at_once_after_the_lighting_cut() {
  for is_probed in [false, true] {
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut refill: SkyRefill = SkyRefill::default();
    let whole: Option<SkyRefillParts> = frame(&mut refill, &mut scheduler, 0.0, is_probed);

    frame(&mut refill, &mut scheduler, 0.0, is_probed);
    refill.forget();

    assert_eq!(frame(&mut refill, &mut scheduler, 0.0, is_probed), whole);
  }
}

// Partway through a refill in parts, the probe draws every face a cut left it none of: the refill starts over and fills
// every part that frame, so no rougher mip blurs a face of where the camera was; then it goes on a part a frame.
#[test]
fn fills_every_part_at_once_the_frame_the_probe_completes_its_faces() {
  let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
  let mut refill: SkyRefill = SkyRefill::default();
  let parts = |first: u32, count: u32| {
    Some(SkyRefillParts {
      first,
      count,
      is_cut: true,
    })
  };

  frame(&mut refill, &mut scheduler, 0.0, true);
  frame(&mut refill, &mut scheduler, 0.0, true);
  frame(&mut refill, &mut scheduler, 0.0, true);

  assert_eq!(
    frame_completing(&mut refill, &mut scheduler, 0.0, (true, true)),
    parts(0, SkyRefillParts::PARTS),
    "whatever the budget"
  );
  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, true), parts(0, 1));
}
