use log::LevelFilter;

use crate::log_filter::LogFilter;
use crate::read::log_record::LogRecord;
use crate::tests::log_child::LogChild;

/// The target the child logs by, held to warnings by the rules it starts from.
const HELD: &str = "xrf_held";

#[test]
fn writes_a_record_let_through_by_a_level_raised_over_the_one_rust_log_names_and_writes_it_unstyled() {
  let records: Vec<LogRecord> = LogChild::run(
    "log_setup::logs_before_and_after_its_level_is_raised",
    &[("RUST_LOG", "info,xrf_held=warn"), ("RUST_LOG_STYLE", "always")],
  );
  let texts: Vec<&str> = records
    .iter()
    .filter(|record| record.get_target() == HELD)
    .map(LogRecord::get_text)
    .collect();

  assert_eq!(texts, ["raised"], "{records:?}");
}

/// Child of the test above. Does nothing when run alone.
#[test]
#[ignore = "run by the test above as a process of its own, since a process installs one logger"]
fn logs_before_and_after_its_level_is_raised() {
  let Some(levels) = LogChild::install(LogFilter::from_environment()) else {
    return;
  };

  log::debug!(target: HELD, "held");
  levels.set(Some(HELD), Some(LevelFilter::Debug)).expect("set");
  log::debug!(target: HELD, "raised");
}
