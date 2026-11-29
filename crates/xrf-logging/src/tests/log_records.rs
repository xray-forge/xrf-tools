use std::fmt;
use std::io::Cursor;

use log::{Level, Record};

use crate::line::log_layout::LogLayout;
use crate::line::log_timestamp::LogTimestamp;
use crate::read::log_record::LogRecord;
use crate::read::log_records::LogRecords;

/// The line the logger writes for a record of `level` by `target` saying `text`.
fn line(level: Level, target: &str, text: fmt::Arguments<'_>) -> String {
  LogLayout::format_line(
    &Record::builder().level(level).target(target).args(text).build(),
    &LogTimestamp::of_unix_millis(1_764_000_000_000),
  )
}

fn read(log: &str, offset: usize) -> (Vec<LogRecord>, u64) {
  let mut records: LogRecords<Cursor<&[u8]>> = LogRecords::new(Cursor::new(&log.as_bytes()[offset..]), offset as u64);
  let read: Vec<LogRecord> = records.by_ref().collect();

  (read, records.get_end())
}

#[test]
fn reads_each_record_whole_its_further_lines_included_as_the_logger_wrote_it() {
  let first: String = line(Level::Info, "xrf_game::run", format_args!("one"));
  let second: String = line(
    Level::Error,
    "xrf_logging::log_setup",
    format_args!("two\n   0: frame\n\nlast"),
  );
  let third: String = line(Level::Warn, "xrf_world", format_args!("three"));
  let log: String = format!("{first}{second}{third}");
  let (records, end) = read(&log, 0);

  assert_eq!(records.len(), 3);
  assert_eq!(records[1].get_level(), Level::Error);
  assert_eq!(records[1].get_target(), "xrf_logging::log_setup");
  assert_eq!(records[1].get_text(), "two\n   0: frame\n\nlast");
  assert_eq!(records[1].count_lines(), 4);
  assert_eq!(format!("{}\n", records[1]), second);
  assert_eq!(records[1].get_timestamp(), "2025-11-24T16:00:00.000Z");
  assert_eq!(records[2].get_start(), (first.len() + second.len()) as u64);
  assert_eq!(end, log.len() as u64);
}

#[test]
fn skips_to_the_next_record_from_within_one_and_leaves_an_unended_last_line() {
  let first: String = line(Level::Error, "xrf_game", format_args!("a\nb\nc"));
  let second: String = line(Level::Info, "xrf_game", format_args!("d"));
  let log: String = format!("{first}{second}[2025-11-24T16:00:00.000Z INFO  xrf_game] half");
  let (records, end) = read(&log, first.find('b').expect("a further line"));

  assert_eq!(records.len(), 1, "the record cut into is left out");
  assert_eq!(records[0].get_text(), "d");
  assert_eq!(
    end,
    (first.len() + second.len()) as u64,
    "the unended line is left for a later read"
  );
}

#[test]
fn cuts_a_huge_line_and_a_record_of_too_many_lines_saying_so() {
  let huge: String = "x".repeat(LogRecords::<Cursor<&[u8]>>::LONGEST_LINE * 2);
  let many: String = (0..LogRecord::MOST_LINES + 10)
    .map(|index| format!("line {index}\n"))
    .collect();
  let log: String = format!(
    "{}{}",
    line(Level::Info, "xrf_game", format_args!("{huge}")),
    line(Level::Info, "xrf_game", format_args!("{many}"))
  );
  let (records, _) = read(&log, 0);

  assert_eq!(records.len(), 2);
  assert!(records[0].to_string().len() < huge.len() / 2 + 200);
  assert!(
    records[0]
      .to_string()
      .ends_with(&format!("of its {} bytes]", log.find('\n').expect("a line") + 1))
  );
  assert_eq!(records[1].count_lines(), LogRecord::MOST_LINES + 1);
  assert!(records[1].to_string().ends_with("[11 more lines left out]"));
}
