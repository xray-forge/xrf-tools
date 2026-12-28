use jiff::ZonedDateTime;
use jiff::civil::DateTime;

/// Machine clock time to the second, for screenshot file names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotTime {
  pub(crate) local: DateTime,
}

impl GameScreenshotTime {
  /// File name stamp format, sortable and without colons, which Windows refuses.
  const FILE_STAMP: &'static str = "%Y-%m-%d_%H-%M-%S";

  /// Reads the current time in the machine's time zone, or in UTC when the zone cannot be read.
  pub(crate) fn read_local() -> Self {
    Self {
      local: ZonedDateTime::now().datetime(),
    }
  }

  /// Formats the date and time for a file name, such as `2026-11-30_14-03-22`.
  pub(crate) fn format_stamp(&self) -> String {
    self.local.strftime(Self::FILE_STAMP).to_string()
  }
}
