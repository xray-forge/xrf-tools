use log::{Level, Record};

use crate::tail::log_entry::LogEntry;
use crate::tail::log_tail::LogTail;
use crate::tail::log_taken::LogTaken;

fn keep(tail: &LogTail, level: Level, message: &str) {
  tail.keep(
    &Record::builder()
      .level(level)
      .target("xrf_game::session")
      .args(format_args!("{message}"))
      .build(),
  );
}

fn entry(level: Level, message: &str) -> LogEntry {
  LogEntry {
    level,
    target: String::from("xrf_game::session"),
    message: String::from(message),
  }
}

#[test]
fn keeps_records_at_its_level_or_above_as_entries_taken_once() {
  let tail: LogTail = LogTail::new(Level::Info, 10);

  keep(&tail, Level::Debug, "a buffer allocated");
  keep(&tail, Level::Info, "level opened");
  keep(&tail, Level::Error, "a sector failed");

  assert_eq!(
    tail.take(),
    LogTaken {
      entries: vec![
        entry(Level::Info, "level opened"),
        entry(Level::Error, "a sector failed")
      ],
      dropped: 0,
    }
  );
  assert_eq!(tail.take(), LogTaken::default());
}

#[test]
fn lets_the_oldest_go_once_full_and_counts_them_until_taken() {
  let tail: LogTail = LogTail::new(Level::Info, 2);

  for message in ["one", "two", "three", "four"] {
    keep(&tail, Level::Warn, message);
  }

  assert_eq!(
    tail.take(),
    LogTaken {
      entries: vec![entry(Level::Warn, "three"), entry(Level::Warn, "four")],
      dropped: 2,
    }
  );

  keep(&tail, Level::Warn, "five");

  assert_eq!(tail.take().dropped, 0, "the count starts again at each take");
}

#[test]
fn keeps_lower_records_once_its_level_is_lowered_and_none_once_raised() {
  let tail: LogTail = LogTail::new(Level::Info, 10);

  tail.set_level(Level::Debug);
  keep(&tail, Level::Debug, "a buffer allocated");
  tail.set_level(Level::Warn);
  keep(&tail, Level::Info, "level opened");

  assert_eq!(tail.get_level(), Level::Warn);
  assert_eq!(tail.take().entries, vec![entry(Level::Debug, "a buffer allocated")]);
}
