use crate::feature::weather::sky::prefilter::sky_refill::SkyRefill;
use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

fn frame(
  refill: &mut SkyRefill,
  scheduler: &mut TimeSliceScheduler,
  budget: f32,
  is_probed: bool,
) -> Option<SkyRefillParts> {
  frame_completing(refill, scheduler, budget, (is_probed, false))
}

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

  // The abandoned frame filled nothing, so the cube keeps its content.
  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, false), None);
  refill.abandon_frame();

  assert_eq!(frame(&mut refill, &mut scheduler, 0.0, false), None);
}

// After a lighting cut partway through a refill every mip holds the old sky, so the cube is filled whole that frame,
// with or without the probe's first mip.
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

// The probe draws every face after a cut partway through a refill, so the refill restarts and fills every part that
// frame; otherwise a rougher mip would blur faces of the old place.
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
