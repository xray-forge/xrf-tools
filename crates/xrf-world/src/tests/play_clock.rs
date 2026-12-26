use std::time::{Duration, Instant};

use crate::host::world_host_pause::WorldHostPause;
use crate::play_clock::PlayClock;

fn ms(milliseconds: u64) -> Duration {
  Duration::from_millis(milliseconds)
}

fn paused_at(milliseconds: u64) -> Option<WorldHostPause> {
  Some(WorldHostPause { at: ms(milliseconds) })
}

#[test]
fn plays_with_the_frames_until_paused() {
  let start: Instant = Instant::now();
  let mut clock: PlayClock = PlayClock::default();

  assert_eq!(clock.advance(start, None), start);
  assert_eq!(clock.advance(start + ms(1_000), None), start + ms(1_000));
}

#[test]
fn stands_while_paused_and_moves_by_each_step() {
  let start: Instant = Instant::now();
  let mut clock: PlayClock = PlayClock::default();

  clock.advance(start, None);

  // Paused at the host's 7 s, the world stays at the last frame however long the frames run on.
  let held: Instant = clock.advance(start + ms(1_000), paused_at(7_000));

  assert_eq!(held, start);
  assert_eq!(clock.advance(start + ms(5_000), paused_at(7_000)), held);

  // A step of one tick moves the world by as much.
  assert_eq!(clock.advance(start + ms(6_000), paused_at(7_010)), held + ms(10));
}

#[test]
fn goes_on_from_where_it_stood_once_the_pause_ends() {
  let start: Instant = Instant::now();
  let mut clock: PlayClock = PlayClock::default();

  clock.advance(start, None);
  clock.advance(start + ms(1_000), paused_at(3_000));
  clock.advance(start + ms(4_000), paused_at(3_000));

  // Paused from 0 s to 4 s: the world does not jump, and is four seconds behind from now on.
  assert_eq!(clock.advance(start + ms(4_500), None), start + ms(500));
  assert_eq!(clock.get_played(start + ms(10_000)), start + ms(6_000));
}

#[test]
fn never_runs_ahead_of_the_frames() {
  let start: Instant = Instant::now();
  let mut clock: PlayClock = PlayClock::default();

  clock.advance(start, paused_at(0));

  // A minute of steps within one second of frames only catches up with the frames' clock.
  assert_eq!(clock.advance(start + ms(1_000), paused_at(60_000)), start + ms(1_000));
}

#[test]
fn catches_up_with_the_frames_for_a_sequence() {
  let start: Instant = Instant::now();
  let mut clock: PlayClock = PlayClock::default();

  clock.advance(start, None);
  clock.advance(start + ms(1_000), paused_at(0));
  clock.advance(start + ms(3_000), paused_at(0));

  assert_eq!(clock.catch_up(start + ms(4_000)), start + ms(4_000));
  assert_eq!(clock.advance(start + ms(5_000), None), start + ms(5_000));
}
