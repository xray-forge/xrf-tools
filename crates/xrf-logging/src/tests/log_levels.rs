use std::cell::Cell;
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use log::{Level, LevelFilter, Metadata, Record};

use crate::levels::log_level_change::LogLevelChange;
use crate::levels::log_levels::LogLevels;
use crate::log_filter::LogFilter;
use crate::tests::log_deciding::LogDeciding;

fn passes(levels: &LogLevels, target: &str, level: Level) -> bool {
  levels.enabled(&Metadata::builder().target(target).level(level).build())
}

#[test]
fn a_level_set_for_every_target_lets_through_a_record_the_start_dropped_and_leaves_quiet_targets_held() {
  let levels: LogLevels = LogLevels::new(LogFilter::without_directives());

  assert!(!passes(&levels, "xrf_world::weather", Level::Trace));

  levels.set(None, Some(LevelFilter::Trace)).expect("set");

  assert!(passes(&levels, "xrf_world::weather", Level::Trace));
  assert!(
    !passes(&levels, "naga::front", Level::Info),
    "a target held to warnings by name stays held"
  );

  levels.set(None, None).expect("taken back");

  assert!(!passes(&levels, "xrf_world::weather", Level::Trace));
}

#[test]
fn a_level_set_for_one_prefix_lets_through_that_prefix_alone_until_taken_back() {
  let levels: LogLevels = LogLevels::new(LogFilter::from_directives("info"));

  levels.set(Some("xrf_world"), Some(LevelFilter::Trace)).expect("set");

  assert!(passes(&levels, "xrf_world::weather", Level::Trace));
  assert!(!passes(&levels, "xrf_game::console", Level::Debug));
  assert_eq!(levels.find_level("xrf_world"), LevelFilter::Trace);
  assert_eq!(
    levels.list_changes(),
    vec![LogLevelChange {
      target: Some(String::from("xrf_world")),
      level: LevelFilter::Trace,
    }]
  );

  levels.set(Some("xrf_world"), None).expect("taken back");

  assert_eq!(levels.find_level("xrf_world::weather"), LevelFilter::Info);
  assert!(levels.list_changes().is_empty());
}

#[test]
fn a_thread_that_decided_by_the_old_filter_takes_the_new_one_once_a_level_is_set() {
  let levels: LogLevels = LogLevels::new(LogFilter::from_directives("info"));

  levels.set(Some("xrf_audio"), Some(LevelFilter::Warn)).expect("set");

  thread::scope(|scope| {
    let (before, after) = scope
      .spawn(|| {
        let before: bool = passes(&levels, "xrf_audio::mixer", Level::Debug);

        // The thread keeps the filter it decided by; a change on another thread must still reach it.
        thread::scope(|inner| {
          inner
            .spawn(|| levels.set(Some("xrf_audio"), Some(LevelFilter::Debug)).expect("set"))
            .join()
            .expect("joined");
        });

        (before, passes(&levels, "xrf_audio::mixer", Level::Debug))
      })
      .join()
      .expect("joined");

    assert!(!before);
    assert!(after);
  });
}

#[test]
fn threads_logging_while_levels_are_set_each_decide_by_a_filter_standing_and_end_on_the_last() {
  const LOGGERS: usize = 4;

  let levels: LogLevels = LogLevels::new(LogFilter::from_directives("info"));
  let is_done: AtomicBool = AtomicBool::new(false);
  let started: Barrier = Barrier::new(LOGGERS + 1);

  levels.set(Some("xrf_audio"), Some(LevelFilter::Debug)).expect("set");

  thread::scope(|scope| {
    let loggers: Vec<thread::ScopedJoinHandle<'_, bool>> = (0..LOGGERS)
      .map(|_| {
        scope.spawn(|| {
          // Each keeps a filter before the changes begin, so each change reaches a thread holding an older one.
          passes(&levels, "xrf_world::weather", Level::Debug);
          started.wait();

          while !is_done.load(Ordering::Acquire) {
            passes(&levels, "xrf_world::weather", Level::Debug);
          }

          // Once the last change is made, the thread decides by it.
          passes(&levels, "xrf_world::weather", Level::Debug)
        })
      })
      .collect();

    started.wait();

    for round in 0..200 {
      let level: LevelFilter = if round % 2 == 0 {
        LevelFilter::Debug
      } else {
        LevelFilter::Warn
      };

      levels.set(Some("xrf_world"), Some(level)).expect("set");
    }

    is_done.store(true, Ordering::Release);

    for logger in loggers {
      assert!(
        !logger.join().expect("joined"),
        "each thread ends on the last change, warnings"
      );
    }
  });

  assert!(passes(&levels, "xrf_world::weather", Level::Warn));
}

#[test]
fn a_record_whose_message_logs_another_while_it_is_decided_is_decided_too() {
  let levels: LogLevels = LogLevels::new(LogFilter::from_directives("info/needle"));

  levels.set(Some("xrf_game"), Some(LevelFilter::Debug)).expect("set");

  let inner: Cell<Option<bool>> = Cell::new(None);
  let message: LogDeciding<'_> = LogDeciding {
    levels: &levels,
    inner: &inner,
  };
  let outer: bool = levels.matches(
    &Record::builder()
      .level(Level::Debug)
      .target("xrf_game::console")
      .args(format_args!("{message}"))
      .build(),
  );

  assert_eq!(
    inner.get(),
    Some(true),
    "the message's own record was decided, with the change set"
  );
  assert!(outer, "the message holds the needle");
}

#[test]
fn refuses_a_change_past_the_most_that_may_stand_but_takes_one_back() {
  let levels: LogLevels = LogLevels::new(LogFilter::without_directives());

  for index in 0..LogLevels::MOST_CHANGES {
    levels
      .set(Some(&format!("target_{index}")), Some(LevelFilter::Trace))
      .expect("set");
  }

  assert!(levels.set(Some("one_more"), Some(LevelFilter::Trace)).is_err());
  assert!(levels.set(Some("target_0"), Some(LevelFilter::Debug)).is_ok());
  assert!(levels.set(Some("target_1"), None).is_ok());
}

#[test]
fn says_the_rules_it_started_from() {
  assert_eq!(
    LogFilter::from_directives("warn,xrf_world=debug").describe(),
    "RUST_LOG 'warn,xrf_world=debug'"
  );
  assert!(LogFilter::without_directives().describe().contains("naga, wgpu"));
}
