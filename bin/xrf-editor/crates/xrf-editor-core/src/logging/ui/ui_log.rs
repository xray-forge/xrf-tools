use std::fmt::Arguments;
use std::io;
use std::time::SystemTime;

use log::{Level, Record};
use xrf_logging::{LogFile, LogFilter, LogLayout, LogTimestamp};

use crate::logging::ui::UiLogEntry;
use crate::logging::ui::ui_log_filter::UiLogFilter;
use crate::logging::ui::ui_log_writer::UiLogWriter;

/// UI log of the run: webview records, written unbuffered to the UI log file only.
///
/// A record goes under the target `xrf_ui::<scope>`, passes the backend's filter rules, and is laid out as a backend
/// line with the webview's time in milliseconds. When the run log or the UI log file did not open, the log is closed
/// ([`Self::closed`]) and writes nothing.
pub struct UiLog {
  open: Option<OpenUiLog>,
}

/// File of an open UI log with the filter its records pass.
struct OpenUiLog {
  filter: UiLogFilter,
  writer: UiLogWriter,
}

impl UiLog {
  /// Target of every UI record, with each scope as a module of it, so `RUST_LOG=xrf_ui=debug` selects them all.
  pub const TARGET: &'static str = "xrf_ui";

  /// Prefix of every scoped record's target.
  pub(super) const SCOPE_PREFIX: &'static str = "xrf_ui::";

  /// Creates a log that writes the records `rules` pass to `log`. The first line names the application at `version`,
  /// regardless of the rules.
  pub(crate) fn open(log: LogFile, version: &str, rules: &LogFilter) -> Self {
    let LogFile { path, file } = log;
    let writer: UiLogWriter = UiLogWriter::new(file);

    let _ = writer.write(&LogLayout::format_line(
      &Record::builder()
        .level(Level::Info)
        .target(Self::TARGET)
        .args(format_args!("xrf-editor {version} UI logging to '{}'", path.display()))
        .build(),
      &LogTimestamp::of_system_time(SystemTime::now()),
    ));

    Self {
      open: Some(OpenUiLog {
        filter: UiLogFilter::new(rules),
        writer,
      }),
    }
  }

  /// Creates a log without a file, which writes nothing and passes no level.
  pub fn closed() -> Self {
    Self { open: None }
  }

  /// Creates a log that writes to a new file at `path`, filtered by `filters` in `RUST_LOG` syntax.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be created.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn create_fixture(path: &std::path::Path, filters: &str) -> io::Result<Self> {
    Ok(Self::open(
      LogFile::create(path.to_path_buf())?,
      "fixture",
      &LogFilter::from_directives(filters),
    ))
  }

  /// Returns the most verbose level at which any record under [`Self::TARGET`] or its scopes can be written, or `None`
  /// when none can.
  ///
  /// The webview drops records below it before sending. Some scopes may be written at a less verbose level only, so
  /// [`Self::write`] filters each record again.
  pub fn get_level(&self) -> Option<Level> {
    self.open.as_ref().and_then(|open| open.filter.get_level())
  }

  /// Writes `entry` in one call when the filter passes it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write(&self, entry: &UiLogEntry<'_>) -> io::Result<()> {
    let Some(OpenUiLog { filter, writer }) = &self.open else {
      return Ok(());
    };
    let target: String = match entry.scope.is_empty() {
      true => String::from(Self::TARGET),
      false => format!("{}{}", Self::SCOPE_PREFIX, entry.scope),
    };
    let message: Arguments<'_> = format_args!("{}", entry.message);
    let record: Record<'_> = Record::builder()
      .level(entry.level)
      .target(&target)
      .args(message)
      .build();

    if !filter.matches(&record) {
      return Ok(());
    }

    writer.write(&LogLayout::format_line(
      &record,
      &LogTimestamp::of_unix_millis(entry.time),
    ))
  }
}
