use std::time::{Duration, Instant};

use crate::clock::loop_clock::LoopClock;

#[test]
fn stands_each_tick_a_step_after_the_last() {
  let anchor: Instant = Instant::now();
  let clock: LoopClock = LoopClock::new(anchor, LoopClock::DEFAULT_TICK_RATE);

  assert_eq!(clock.get_step(), Duration::from_millis(10));
  assert_eq!(clock.get_instant(0), anchor);
  assert_eq!(clock.get_instant(250), anchor + Duration::from_millis(2500));
  assert_eq!(clock.get_tick_at(anchor + Duration::from_micros(29_999)), 2);
  assert_eq!(clock.get_tick_at(anchor + Duration::from_millis(30)), 3);
}

#[test]
fn takes_a_zero_rate_as_one_tick_a_second() {
  assert_eq!(LoopClock::new(Instant::now(), 0).get_step(), Duration::from_secs(1));
}

#[test]
fn gives_up_the_time_it_fell_behind() {
  let anchor: Instant = Instant::now();
  let mut clock: LoopClock = LoopClock::new(anchor, 100);
  let now: Instant = anchor + Duration::from_secs(5);

  clock.slip(40, now);

  assert_eq!(clock.get_instant(40), now);
  assert_eq!(clock.get_tick_at(now), 40);
}

#[test]
fn counts_from_the_tick_it_slipped_to_however_long_that_took_to_reach() {
  // More time than an instant can go back by.
  let tick: u64 = u64::MAX / 2;
  let now: Instant = Instant::now();
  let mut clock: LoopClock = LoopClock::new(now, 100);

  clock.slip(tick, now);

  assert_eq!(clock.get_instant(tick), now);
  assert_eq!(clock.get_instant(tick + 1), now + clock.get_step());
  assert_eq!(clock.get_tick_at(now + clock.get_step()), tick + 1);
}
