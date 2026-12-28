use xrf_job::{ThreadHeartbeat, ThreadPulse};

use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_freeze_detector::GameFreezeDetector;

/// Threads of a run, by names that no other test's have.
struct Threads {
  heartbeats: Vec<ThreadHeartbeat>,
  names: &'static [&'static str],
  detector: GameFreezeDetector,
}

impl Threads {
  fn start(names: &'static [&'static str]) -> Self {
    Self {
      heartbeats: names.iter().map(|name| ThreadHeartbeat::start(name)).collect(),
      names,
      detector: GameFreezeDetector::default(),
    }
  }

  fn look(&mut self) -> Option<GameCrashEvent> {
    let pulses: Vec<ThreadPulse> = ThreadHeartbeat::read_all()
      .into_iter()
      .filter(|pulse| self.names.contains(&pulse.name))
      .collect();

    self.detector.look(pulses)
  }

  /// Looks `count` times, none of which tells anything.
  fn look_on(&mut self, count: u32) {
    for look in 0..count {
      assert_eq!(self.look(), None, "look {look}");
    }
  }
}

#[test]
fn finds_a_freeze_and_its_end_and_names_the_longest_stuck_thread_first() {
  let mut threads: Threads = Threads::start(&["freeze waiting", "freeze stuck", "freeze well"]);

  for heartbeat in &threads.heartbeats {
    heartbeat.beat();
  }

  threads.look_on(4);
  threads.heartbeats[0].beat();

  for _ in 4..GameFreezeDetector::LIMIT {
    threads.heartbeats[2].beat();
    threads.look_on(1);
  }

  let Some(GameCrashEvent::Frozen(freeze)) = threads.look() else {
    panic!("the stuck thread reached the limit");
  };
  let stuck: Vec<(&str, u32)> = freeze
    .threads
    .iter()
    .map(|thread| (thread.name.as_str(), thread.seconds))
    .collect();

  assert_eq!(stuck, [("freeze stuck", 20), ("freeze waiting", 16)]);
  assert!(
    freeze
      .to_string()
      .starts_with("The game froze. Threads that stood still: freeze stuck")
  );

  threads.look_on(5);

  for heartbeat in &threads.heartbeats {
    heartbeat.rest();
  }

  assert_eq!(threads.look(), Some(GameCrashEvent::Unfrozen { seconds: 25 }));
  threads.look_on(GameFreezeDetector::LIMIT * 2);
}

#[test]
fn tells_no_more_freezes_than_have_a_dump() {
  let mut threads: Threads = Threads::start(&["freeze again"]);

  for freeze in 0..GameFreezeDetector::MOST + 1 {
    threads.heartbeats[0].beat();
    threads.look_on(GameFreezeDetector::LIMIT);

    let is_told: bool = threads.look().is_some();

    threads.heartbeats[0].beat();

    assert_eq!(is_told, freeze < GameFreezeDetector::MOST);
    assert_eq!(threads.look().is_some(), is_told, "its end is told too");
  }
}
