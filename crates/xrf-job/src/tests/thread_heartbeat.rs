use std::thread;

use crate::{ThreadHeartbeat, ThreadPulse};

fn read(name: &str) -> Option<ThreadPulse> {
  ThreadHeartbeat::read_all().into_iter().find(|pulse| pulse.name == name)
}

#[test]
fn tells_a_thread_that_stays_in_one_turn_from_one_that_goes_on_or_rests() {
  let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("turns");
  let look = || read("turns").expect("the heartbeat is listed");
  let unstarted: ThreadPulse = look();

  assert!(!look().is_same_turn(&unstarted), "no turn has begun");

  heartbeat.beat();

  let first: ThreadPulse = look();

  assert!(look().is_same_turn(&first));

  heartbeat.beat();
  assert!(!look().is_same_turn(&first), "the next turn is another one");

  heartbeat.rest();

  let resting: ThreadPulse = look();

  assert!(!look().is_same_turn(&resting), "a rest may take any time");

  heartbeat.rest();
  assert_eq!(look(), resting, "a second rest changes nothing");

  heartbeat.beat();
  heartbeat.rest();
  heartbeat.beat();
  assert!(!look().is_same_turn(&first));
}

#[test]
fn lists_a_thread_only_while_it_holds_its_heartbeat() {
  let pulse: ThreadPulse = thread::spawn(|| {
    let _heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("short");

    read("short").expect("the heartbeat is listed")
  })
  .join()
  .expect("the thread ends");

  assert_eq!(read("short"), None);

  if cfg!(any(windows, target_os = "macos")) {
    assert_ne!(pulse.thread.0, 0, "the system names every thread");
  }
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn rests_during_a_wait_inside_a_turn_and_starts_no_turn_after_one_at_rest() {
  thread::spawn(|| {
    let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("waits");
    let look = || read("waits").expect("the heartbeat is listed");

    heartbeat.beat();

    let turn: ThreadPulse = look();
    let is_resting: bool = ThreadHeartbeat::rest_during(|| !look().is_same_turn(&look()));
    let next: ThreadPulse = look();

    assert!(is_resting, "the wait is no turn");
    assert!(!next.is_same_turn(&turn));
    assert!(look().is_same_turn(&next), "a new turn follows the wait");

    heartbeat.rest();

    let resting: ThreadPulse = look();

    ThreadHeartbeat::rest_during(|| assert_eq!(look(), resting));
    assert_eq!(look(), resting);
  })
  .join()
  .expect("the thread ends");
}
