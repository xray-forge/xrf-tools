use std::fmt::{self, Display, Formatter};
use std::time::SystemTime;

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;

/// UTC moment for log stamps (milliseconds) and run names (seconds). Moments past the end of year 9999 clamp to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LogTimestamp {
  instant: Timestamp,
}

impl LogTimestamp {
  /// File name stamp format, without colons, which Windows forbids.
  const FILE_STAMP: &'static str = "%Y-%m-%dT%H-%M-%SZ";

  /// Creates the moment of `time`.
  pub fn of_system_time(time: SystemTime) -> Self {
    Self {
      instant: Timestamp::try_from(time).unwrap_or(Timestamp::MAX),
    }
  }

  /// Creates the moment `millis` after the epoch, as the webview clock reports it.
  pub fn of_unix_millis(millis: u64) -> Self {
    Self {
      instant: i64::try_from(millis)
        .ok()
        .and_then(|millis| Timestamp::from_millisecond(millis).ok())
        .unwrap_or(Timestamp::MAX),
    }
  }

  /// Parses a run file name stamp such as `2026-11-22T10-30-05Z`.
  pub(crate) fn parse_file_stamp(stamp: &str) -> Option<Self> {
    DateTime::strptime(Self::FILE_STAMP, stamp)
      .and_then(|time| Offset::UTC.to_timestamp(time))
      .ok()
      .map(|instant| Self { instant })
  }

  /// Returns the start of this moment's second.
  pub(crate) fn floor_to_second(self) -> Self {
    Self {
      instant: Timestamp::from_second(self.instant.as_second()).unwrap_or(self.instant),
    }
  }

  /// Formats the run file name stamp, such as `2026-11-22T10-30-05Z`: the moment's second, sortable as text.
  pub fn format_file_stamp(&self) -> String {
    self.instant.strftime(Self::FILE_STAMP).to_string()
  }
}

/// Formats RFC 3339 to the millisecond, such as `2026-11-22T10:30:05.250Z`.
impl Display for LogTimestamp {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:.3}", self.instant)
  }
}
