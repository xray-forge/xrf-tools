use std::time::{Duration, Instant};

use crate::frame::timing::pacing::undrawn_pacer::UndrawnPacer;

const BACKGROUND: Option<Duration> = Some(Duration::from_nanos(33_333_333));

#[test]
fn runs_an_undrawn_frame_an_interval_after_the_last_whatever_came_between() {
  let last: Instant = Instant::now();

  assert_eq!(
    UndrawnPacer::get_wait(last, BACKGROUND, last),
    BACKGROUND,
    "a whole interval to wait"
  );
  // A command taken 20 ms in moves nothing: what is left is waited, not the interval again.
  assert_eq!(
    UndrawnPacer::get_wait(last, BACKGROUND, last + Duration::from_millis(20)),
    Some(Duration::from_nanos(13_333_333))
  );
  assert_eq!(
    UndrawnPacer::get_wait(last, BACKGROUND, last + BACKGROUND.unwrap()),
    None
  );
  assert_eq!(
    UndrawnPacer::get_wait(last, BACKGROUND, last + Duration::from_secs(1)),
    None
  );
}

#[test]
fn looks_again_at_the_windows_within_a_slow_interval_and_keeps_a_look_without_a_limit() {
  let last: Instant = Instant::now();
  let slow: Option<Duration> = Some(Duration::from_millis(200));

  assert_eq!(UndrawnPacer::get_wait(last, slow, last), Some(UndrawnPacer::LOOK));
  assert_eq!(
    UndrawnPacer::get_wait(last, slow, last + Duration::from_millis(180)),
    Some(Duration::from_millis(20))
  );
  assert_eq!(UndrawnPacer::get_wait(last, None, last), Some(UndrawnPacer::UNLIMITED));
  assert_eq!(UndrawnPacer::get_wait(last, None, last + UndrawnPacer::UNLIMITED), None);
}
