use std::time::{Duration, Instant};

use crate::frame::timing::pacing::frame_pacer::FramePacer;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::pacing::spin_sleep::SpinSleep;

const INTERVAL: Option<Duration> = Some(Duration::from_millis(8));

#[test]
fn keeps_frames_due_in_step_and_submits_a_late_one_at_once() {
  let start: Instant = Instant::now();
  let mut pacer: FramePacer = FramePacer::default();

  pacer.begin(start, INTERVAL);
  assert_eq!(pacer.get_due(), Some(start));

  // Started early by the lead, and still due one step after the last.
  pacer.begin(start + Duration::from_millis(6), INTERVAL);
  assert_eq!(pacer.get_due(), Some(start + Duration::from_millis(8)));

  // Started past its due time: due at once, with later steps counted from there.
  pacer.begin(start + Duration::from_millis(20), INTERVAL);
  assert_eq!(pacer.get_due(), Some(start + Duration::from_millis(20)));
}

#[test]
fn starts_the_next_frame_its_slowest_recent_work_ahead_of_its_due() {
  let mut pacer: FramePacer = FramePacer::default();
  let start: Instant = Instant::now();

  pacer.begin(start, INTERVAL);
  pacer.note_ready();

  let lead: Duration = pacer.get_lead();
  let took: Duration = lead - FramePacer::MARGIN;

  assert!(took < Duration::from_millis(100), "{took:?}");
  assert_eq!(pacer.get_start(INTERVAL), Some(start + Duration::from_millis(8) - lead));

  // A quicker frame after a slower one keeps most of the slower one's lead.
  pacer.begin(Instant::now(), INTERVAL);
  pacer.note_ready();
  assert!(pacer.get_lead() >= lead.mul_f32(FramePacer::LEAD_KEPT));
}

#[test]
fn starts_a_low_latency_frame_exactly_its_lead_ahead_and_submits_it_on_its_step() {
  let start: Instant = Instant::now();
  let mut pacer: FramePacer = FramePacer::default();

  pacer.set_pacing(FramePacing::LowLatency);
  pacer.begin(start, INTERVAL);
  pacer.note_ready();

  let lead: Duration = pacer.get_lead();
  let next_due: Instant = start + Duration::from_millis(8);

  // Its margin is the short one, since the start is waited out exactly.
  assert!(lead >= FramePacer::LOW_LATENCY_MARGIN && lead < FramePacer::MARGIN + Duration::from_millis(100));
  // Woken early enough to spin out the rest, then started exactly its lead before its due time.
  assert_eq!(
    pacer.get_start(INTERVAL),
    Some(next_due - lead - SpinSleep::SPUN - FramePacer::MARGIN)
  );

  pacer.wait_for_start(INTERVAL);

  // Begun at its start time, not at the wake, which a loaded machine can delay past the short low-latency lead, where
  // the frame would be submitted at once.
  let started: Instant = next_due - lead;

  assert!(Instant::now() >= started);
  pacer.begin(started, INTERVAL);
  // Still due on the step it started ahead of, and submitted no earlier.
  assert_eq!(pacer.get_due(), Some(next_due));
  pacer.wait_for_submit();
  assert!(Instant::now() >= next_due);
}

#[test]
fn a_frame_of_no_low_latency_window_never_waits_before_it_starts() {
  let mut pacer: FramePacer = FramePacer::default();

  pacer.begin(Instant::now(), Some(Duration::from_secs(60)));

  let waiting: Instant = Instant::now();

  pacer.wait_for_start(Some(Duration::from_secs(60)));
  assert!(waiting.elapsed() < Duration::from_secs(1));
}

#[test]
fn neither_waits_nor_leads_without_a_limit() {
  let mut pacer: FramePacer = FramePacer::default();

  pacer.begin(Instant::now(), None);
  pacer.note_ready();

  assert_eq!(pacer.get_due(), None);
  assert_eq!(pacer.get_start(None), None);
}

#[test]
fn a_long_wait_for_the_image_does_not_lengthen_the_lead() {
  let wait: Duration = Duration::from_secs(60);
  let mut pacer: FramePacer = FramePacer::default();

  pacer.set_pacing(FramePacing::LowLatency);
  pacer.begin(Instant::now() - wait, INTERVAL);
  pacer.note_image_wait(wait);
  pacer.note_ready();

  assert!(pacer.get_lead() >= FramePacer::IMAGE_WAIT_COUNTED);
  assert!(pacer.get_lead() < Duration::from_secs(1), "{:?}", pacer.get_lead());
}

#[test]
fn shows_a_low_latency_frame_its_slowest_recent_gpu_time_after_its_due() {
  let start: Instant = Instant::now();
  let mut pacer: FramePacer = FramePacer::default();

  pacer.set_pacing(FramePacing::LowLatency);
  pacer.begin(start, INTERVAL);
  assert_eq!(pacer.get_shown_at(), None, "no GPU time is known");

  pacer.note_gpu_time(Duration::from_millis(5));
  pacer.note_gpu_time(Duration::from_millis(4));
  pacer.begin(start, INTERVAL);

  let hold: Duration = Duration::from_millis(5) + FramePacer::GPU_MARGIN;
  let due: Instant = pacer.get_due().expect("a limited frame is due");

  assert_eq!(pacer.get_shown_at(), Some(due + hold));

  // A slower GPU moves the hold a step a frame.
  pacer.note_gpu_time(Duration::from_millis(12));
  pacer.begin(start, INTERVAL);

  let due: Instant = pacer.get_due().expect("a limited frame is due");

  assert_eq!(pacer.get_shown_at(), Some(due + hold + FramePacer::HOLD_STEP));

  // A GPU slower than the limit is held no longer than an interval.
  for _ in 0..100 {
    pacer.begin(start, INTERVAL);
  }

  let due: Instant = pacer.get_due().expect("a limited frame is due");

  assert_eq!(pacer.get_shown_at(), Some(due + Duration::from_millis(8)));

  // Nor longer than a new, shorter interval, however far the hold then moves.
  let raised: Duration = Duration::from_millis(3);

  pacer.begin(start, Some(raised));

  let due: Instant = pacer.get_due().expect("a limited frame is due");

  assert_eq!(pacer.get_shown_at(), Some(due + raised));
}

#[test]
fn a_hitch_leads_by_no_more_than_an_interval() {
  let mut pacer: FramePacer = FramePacer::default();

  pacer.begin(Instant::now() - Duration::from_secs(60), INTERVAL);
  pacer.note_ready();
  pacer.begin(Instant::now(), INTERVAL);

  assert_eq!(pacer.get_lead(), Duration::from_millis(8));
}

#[test]
fn shows_a_frame_once_done_without_a_limit_or_a_low_latency_window() {
  let mut pacer: FramePacer = FramePacer::default();

  pacer.note_gpu_time(Duration::from_millis(5));
  pacer.begin(Instant::now(), INTERVAL);
  assert_eq!(pacer.get_shown_at(), None);

  pacer.set_pacing(FramePacing::LowLatency);
  pacer.begin(Instant::now(), None);
  assert_eq!(pacer.get_shown_at(), None);
}
