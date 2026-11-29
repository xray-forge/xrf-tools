use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Wake, Waker};

use log::{Level, Record};

use crate::tail::log_entry::LogEntry;
use crate::tail::log_watch::LogWatch;
use crate::tail::log_watches::LogWatches;

/// Counts the wakes it is asked for.
#[derive(Default)]
struct CountingWake(AtomicUsize);

impl Wake for CountingWake {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    self.0.fetch_add(1, Ordering::AcqRel);
  }
}

/// Shows `watches` a record of `target` saying `message`, as the logger shows it each record it takes.
fn see(watches: &LogWatches, target: &str, message: &str) {
  watches.see(
    &Record::builder()
      .level(Level::Debug)
      .target(target)
      .args(format_args!("{message}"))
      .build(),
  );
}

fn entry(target: &str, message: &str) -> LogEntry {
  LogEntry {
    level: Level::Debug,
    target: String::from(target),
    message: String::from(message),
  }
}

#[test]
fn hands_a_watch_the_first_record_containing_its_text() {
  let watches: Arc<LogWatches> = Arc::new(LogWatches::default());
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let paused: LogWatch = watches.arm("Game loop paused", None, Waker::from(Arc::clone(&wakes)));
  let by_target: LogWatch = watches.arm("console::line", None, Waker::from(Arc::clone(&wakes)));

  see(&watches, "xrf_game_loop", "Game loop resumed at tick 3");

  assert_eq!(paused.take_met(), None);
  assert_eq!(wakes.0.load(Ordering::Acquire), 0);

  see(&watches, "xrf_game_loop", "Game loop paused at tick 4 by developer");
  see(&watches, "xrf_game_loop", "Game loop paused at tick 9 by developer");
  see(
    &watches,
    "xrf_game::console::line",
    "Console line from the bridge: pause",
  );

  // The first match alone, once; its text matched as written, in the message or the target.
  assert_eq!(
    paused.take_met(),
    Some(entry("xrf_game_loop", "Game loop paused at tick 4 by developer"))
  );
  assert_eq!(paused.take_met(), None);
  assert_eq!(
    by_target.take_met(),
    Some(entry("xrf_game::console::line", "Console line from the bridge: pause"))
  );
  assert_eq!(wakes.0.load(Ordering::Acquire), 2, "each woken once, as it met");
  assert_eq!(watches.count_armed(), 0, "a met watch costs the logger nothing more");

  drop(paused);
  drop(by_target);

  assert_eq!(watches.count_armed(), 0);
}

#[test]
fn matches_nothing_logged_before_it_was_armed() {
  let watches: Arc<LogWatches> = Arc::new(LogWatches::default());
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());

  see(&watches, "xrf_game", "New game starts 393 squads of 937 members");

  let watch: LogWatch = watches.arm("New game starts", None, Waker::from(Arc::clone(&wakes)));

  assert_eq!(watch.take_met(), None);
  assert_eq!(watches.count_armed(), 1);

  // Case counts: a text is matched as written.
  see(&watches, "xrf_game", "new game starts again");

  assert_eq!(watch.take_met(), None);

  drop(watch);

  assert_eq!(watches.count_armed(), 0, "dropped, it is disarmed");

  see(&watches, "xrf_game", "New game starts 393 squads of 937 members");

  assert_eq!(wakes.0.load(Ordering::Acquire), 0);
}

#[test]
fn sees_every_target_but_the_one_it_leaves_out() {
  let watches: Arc<LogWatches> = Arc::new(LogWatches::default());
  let wakes: Arc<CountingWake> = Arc::new(CountingWake::default());
  let watch: LogWatch = watches.arm(
    "pause",
    Some("xrf_game::console::line"),
    Waker::from(Arc::clone(&wakes)),
  );

  // The left-out target's records, its name matched whole, never meet it; a target it starts does.
  see(
    &watches,
    "xrf_game::console::line",
    "Console line from the bridge: pause",
  );

  assert_eq!(watch.take_met(), None);
  assert_eq!(wakes.0.load(Ordering::Acquire), 0);
  assert_eq!(watches.count_armed(), 1);

  see(&watches, "xrf_game::console::line::echo", "pause");

  assert_eq!(watch.take_met(), Some(entry("xrf_game::console::line::echo", "pause")));
  assert_eq!(wakes.0.load(Ordering::Acquire), 1);
}
