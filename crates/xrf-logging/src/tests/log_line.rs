use log::{Level, Record};

use crate::line::log_layout::LogLayout;
use crate::line::log_timestamp::LogTimestamp;

#[test]
fn stamps_a_record_to_its_millisecond_and_names_a_run_to_its_second() {
  assert_eq!(LogTimestamp::of_unix_millis(0).to_string(), "1970-01-01T00:00:00.000Z");
  assert_eq!(
    LogTimestamp::of_unix_millis(1_709_210_096_009).to_string(),
    "2024-02-29T12:34:56.009Z"
  );
  assert_eq!(
    LogTimestamp::of_unix_millis(1_709_210_096_999).format_file_stamp(),
    "2024-02-29T12-34-56Z"
  );
  // A webview clock gone wrong must still give a line its stamp.
  assert_eq!(
    LogTimestamp::of_unix_millis(u64::MAX).to_string(),
    "9999-12-30T22:00:00.999Z"
  );
}

#[test]
fn reads_a_runs_stamp_back_to_its_second() {
  let moment: LogTimestamp = LogTimestamp::of_unix_millis(1_709_210_096_999);

  assert_eq!(
    LogTimestamp::parse_file_stamp("2024-02-29T12-34-56Z"),
    Some(moment.floor_to_second())
  );
  assert_eq!(moment.floor_to_second().to_string(), "2024-02-29T12:34:56.000Z");
  assert_eq!(LogTimestamp::parse_file_stamp("2024-02-29T12:34:56Z"), None);
  assert_eq!(LogTimestamp::parse_file_stamp("2023-02-29T12-34-56Z"), None);
}

#[test]
fn lays_a_record_out_under_its_stamp_level_and_target_with_further_lines_indented() {
  for (level, target, text, line) in [
    (
      Level::Error,
      "xrf_game",
      "one",
      "[2024-02-29T12:34:56.009Z ERROR xrf_game] one\n",
    ),
    (
      Level::Warn,
      "xrf_ui::levels",
      "first\nsecond\n\nfourth",
      "[2024-02-29T12:34:56.009Z WARN  xrf_ui::levels] first\n    second\n    \n    fourth\n",
    ),
    (
      Level::Info,
      "",
      "ended\n",
      "[2024-02-29T12:34:56.009Z INFO  ] ended\n    \n",
    ),
  ] {
    assert_eq!(
      LogLayout::format_line(
        &Record::builder()
          .level(level)
          .target(target)
          .args(format_args!("{text}"))
          .build(),
        &LogTimestamp::of_unix_millis(1_709_210_096_009),
      ),
      line
    );
  }
}
