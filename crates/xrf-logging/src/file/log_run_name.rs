use std::time::SystemTime;

use crate::line::log_timestamp::LogTimestamp;

/// Run identity used in file names: application, UTC start second and process id. The log is `<application>.<UTC
/// start>.<process>.log`, such as `xrf-editor.2026-11-22T10-30-05Z.4242.log`, and companions add their suffix before
/// `.log`. Runs order by start, then process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LogRunName {
  application: &'static str,
  /// Run start, to the second.
  start: LogTimestamp,
  process: u32,
}

impl LogRunName {
  pub(crate) const LOG_EXTENSION: &'static str = ".log";

  /// Creates the name of `application`'s run started at `start` in `process`.
  pub(crate) fn new(application: &'static str, start: SystemTime, process: u32) -> Self {
    Self {
      application,
      start: LogTimestamp::of_system_time(start).floor_to_second(),
      process,
    }
  }

  /// Parses run log `name` of `application`; `None` for companions and the legacy `<application>.log` and
  /// `<application>.previous.log`.
  pub(crate) fn parse_log(application: &'static str, name: &str) -> Option<Self> {
    let (start, process) = name
      .strip_prefix(application)?
      .strip_prefix('.')?
      .strip_suffix(Self::LOG_EXTENSION)?
      .rsplit_once('.')?;
    let run: Self = Self {
      application,
      start: LogTimestamp::parse_file_stamp(start)?,
      process: process.parse().ok()?,
    };

    // Only the exact name a run writes is a run's, so pruning never takes a file this application did not name.
    (run.format_log() == name).then_some(run)
  }

  /// Returns the application name, the first word of the run's files.
  pub(crate) fn get_application(&self) -> &'static str {
    self.application
  }

  /// Formats the run's log file name.
  pub(crate) fn format_log(&self) -> String {
    format!("{}{}", self.format_stem(), Self::LOG_EXTENSION)
  }

  /// Formats the run's companion file name ending in `suffix`, such as `.ui.log`.
  pub(crate) fn format_companion(&self, suffix: &str) -> String {
    format!("{}{suffix}", self.format_stem())
  }

  /// Returns whether `name` is the run's log or a companion: its stem, then a suffix ending in `.log`.
  pub(crate) fn is_own_file(&self, name: &str) -> bool {
    name
      .strip_prefix(&self.format_stem())
      .is_some_and(|suffix| suffix.starts_with('.') && suffix.ends_with(Self::LOG_EXTENSION))
  }

  /// Formats the stem shared by the run's files: `<application>.<UTC start>.<process>`.
  fn format_stem(&self) -> String {
    format!(
      "{}.{}.{}",
      self.application,
      self.start.format_file_stamp(),
      self.process
    )
  }
}
