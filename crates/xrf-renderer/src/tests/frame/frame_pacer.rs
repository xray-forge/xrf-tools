use std::time::{Duration, Instant};

use crate::frame::timing::pacing::frame_pacer::FramePacer;
use crate::frame::timing::pacing::frame_pacing::FramePacing;

const INTERVAL: Option<Duration> = Some(Duration::from_millis(8));

#[test]
fn keeps_frames_due_in_step_and_presents_a_late_one_at_once() {
  let start: Instant = Instant::now();
  let mut pacer: FramePacer = FramePacer::default();

  pacer.begin(start, INTERVAL);
  assert_eq!(pacer.get_due(), Some(start));

  // Started a little early, as the lead asks: still due a step after the last.
  pacer.begin(start + Duration::from_millis(6), INTERVAL);
  assert_eq!(pacer.get_due(), Some(start + Duration::from_millis(8)));

  // Started past its due: due at once, the steps after kept from there.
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
fn starts_a_low_latency_frame_exactly_its_lead_ahead_and_presents_it_on_its_step() {
  let start: Instant = Instant::now();
  let mut pacer: FramePacer = FramePacer::default();

  pacer.set_pacing(FramePacing::LowLatency);
  pacer.begin(start, INTERVAL);
  pacer.note_ready();

  let lead: Duration = pacer.get_lead();
  let next_due: Instant = start + Duration::from_millis(8);

  // Its margin is the short one, the start being waited out exactly.
  assert!(lead >= FramePacer::LOW_LATENCY_MARGIN && lead < FramePacer::MARGIN + Duration::from_millis(100));
  // Woken early enough to spin out the rest, then started exactly its lead ahead of its due.
  assert_eq!(
    pacer.get_start(INTERVAL),
    Some(next_due - lead - FramePacer::SPUN - FramePacer::MARGIN)
  );

  pacer.wait_for_start(INTERVAL);

  // Woken no earlier than its start. Begun at that start rather than at the wake, which a loaded machine delays past
  // the short low-latency lead and so past its due, where the frame rightly presents at once.
  let started: Instant = next_due - lead;

  assert!(Instant::now() >= started);
  pacer.begin(started, INTERVAL);
  // Still due on the step it started ahead of, and presented no earlier.
  assert_eq!(pacer.get_due(), Some(next_due));
  pacer.wait_for_present();
  assert!(Instant::now() >= next_due);
}

#[test]
fn paced_at_the_present_never_waits_before_the_frame() {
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
