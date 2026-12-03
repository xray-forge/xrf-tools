use std::time::{Duration, Instant};

use crate::scene::level::level_clock::LevelClock;
use crate::scene::level::level_time::LevelTime;

// A scene made frames after the world first played its level, as the render thread makes it, runs by the world's
// clock: three seconds after the level opened it has lived three seconds, whenever it was made.
#[test]
fn runs_from_the_frame_the_world_opened_the_level_at() {
  let opened: Instant = Instant::now();
  let mut clock: LevelClock = LevelClock::new(opened);

  assert_eq!(clock.get_time(), LevelTime::new(Duration::ZERO));

  clock.set_now(opened + Duration::from_secs(3));

  assert_eq!(clock.get_now(), opened + Duration::from_secs(3));
  assert_eq!(clock.get_time(), LevelTime::new(Duration::from_secs(3)));
  // A sequence's time lands on the frames' clock from the same start.
  assert_eq!(
    clock.get_instant(Duration::from_secs(2)),
    Some(opened + Duration::from_secs(2))
  );
}

// A frame drawn before the level opened, as a sequence paced back to its start, finds it not yet living.
#[test]
fn has_lived_nothing_before_it_opened() {
  let opened: Instant = Instant::now() + Duration::from_secs(5);
  let mut clock: LevelClock = LevelClock::new(opened);

  clock.set_now(opened - Duration::from_secs(1));

  assert_eq!(clock.get_time(), LevelTime::new(Duration::ZERO));
}
