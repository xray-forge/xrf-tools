use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderViewportId;

use crate::level::level_clock::LevelClock;
use crate::level::level_clock_time::LevelClockTime;

const FIRST: RenderViewportId = RenderViewportId(1);
const SECOND: RenderViewportId = RenderViewportId(2);

fn secs(value: u64) -> Duration {
  Duration::from_secs(value)
}

/// The time of a level opened at `opened`, played for `level` and `behind` the frames' clock, in seconds.
fn time(opened: Instant, level: u64, behind: u64) -> LevelClockTime {
  LevelClockTime {
    opened,
    level: secs(level),
    behind: secs(behind),
  }
}

/// The pauses a viewport played through before it showed the level are none of the level's.
#[test]
fn runs_on_from_a_preload_whatever_its_driver_paused_before() {
  let start: Instant = Instant::now() + secs(100);
  let mut clock: LevelClock = LevelClock::default();

  assert_eq!(clock.play_undriven(start), time(start, 0, 0));
  assert_eq!(clock.play_undriven(start + secs(5)), time(start, 5, 0));

  // Shown by a viewport a minute behind.
  assert_eq!(
    clock.play(start + secs(6), FIRST, start + secs(6) - secs(60)),
    time(start, 6, 0)
  );
  // It pauses for two seconds more, one of them stepped, which holds the level for the other.
  assert_eq!(
    clock.play(start + secs(8), FIRST, start + secs(8) - secs(62)),
    time(start, 6, 2)
  );
  assert_eq!(
    clock.play(start + secs(8), FIRST, start + secs(8) - secs(61)),
    time(start, 7, 1)
  );
  // Left resident, it keeps what it was held for.
  assert_eq!(clock.play_undriven(start + secs(10)), time(start, 9, 1));
}

#[test]
fn runs_on_as_another_viewport_takes_it_over() {
  let start: Instant = Instant::now() + secs(100);
  let mut clock: LevelClock = LevelClock::default();

  assert_eq!(clock.play(start, FIRST, start - secs(30)), time(start, 0, 0));
  assert_eq!(clock.play(start + secs(1), SECOND, start + secs(1)), time(start, 1, 0));
  assert_eq!(
    clock.play(start + secs(2), FIRST, start + secs(2) - secs(40)),
    time(start, 2, 0)
  );
}

/// A sequence draws the level at the very time it asks, and the level goes on from its own after it.
#[test]
fn stands_at_a_sequences_times_and_goes_on_from_its_own_after() {
  let start: Instant = Instant::now() + secs(100);
  let mut clock: LevelClock = LevelClock::default();

  clock.play(start, FIRST, start);
  assert_eq!(clock.play(start + secs(5), FIRST, start + secs(1)), time(start, 1, 4));
  assert_eq!(clock.play_sequence(start + secs(600)), time(start, 600, 0));
  // Its viewport forgot its pauses for the sequence.
  assert_eq!(clock.play(start + secs(6), FIRST, start + secs(6)), time(start, 2, 4));
}
