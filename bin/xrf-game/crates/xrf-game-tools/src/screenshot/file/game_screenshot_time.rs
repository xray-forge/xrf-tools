#[cfg(not(windows))]
use std::time::SystemTime;

#[cfg(not(windows))]
use xrf_logging::LogTimestamp;

/// Machine clock time to the second, as screenshot file names carry it, so the player finds files by their own clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotTime {
  /// Full year.
  pub(crate) year: u16,
  /// Month, 1 to 12.
  pub(crate) month: u8,
  /// Day of the month, from 1.
  pub(crate) day: u8,
  /// Hour, 0 to 23.
  pub(crate) hour: u8,
  /// Minute, 0 to 59.
  pub(crate) minute: u8,
  /// Second, 0 to 59.
  pub(crate) second: u8,
}

impl GameScreenshotTime {
  /// Reads the current machine time in its own time zone.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the local time through Win32")]
  pub(crate) fn read_local() -> Self {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::System::SystemInformation::GetLocalTime;

    // SAFETY: `GetLocalTime` only writes the `SYSTEMTIME` it returns, and cannot fail.
    let local: SYSTEMTIME = unsafe { GetLocalTime() };

    Self {
      year: local.wYear,
      month: local.wMonth as u8,
      day: local.wDay as u8,
      hour: local.wHour as u8,
      minute: local.wMinute as u8,
      second: local.wSecond as u8,
    }
  }

  /// Reads the current time in UTC, as the log stamps it.
  #[cfg(not(windows))]
  pub(crate) fn read_local() -> Self {
    // todo: read the machine's own time zone on Linux and macOS, so a screenshot's name carries the local time there
    //  as it does on Windows rather than UTC.
    let stamp: String = LogTimestamp::of_system_time(SystemTime::now()).to_string();
    let number = |from: usize, to: usize| stamp.get(from..to).and_then(|digits| digits.parse::<u16>().ok());

    Self {
      year: number(0, 4).unwrap_or_default(),
      month: number(5, 7).unwrap_or_default() as u8,
      day: number(8, 10).unwrap_or_default() as u8,
      hour: number(11, 13).unwrap_or_default() as u8,
      minute: number(14, 16).unwrap_or_default() as u8,
      second: number(17, 19).unwrap_or_default() as u8,
    }
  }

  /// Formats the date and time for a file name, sortable and without colons, which Windows refuses:
  /// `2026-11-30_14-03-22`.
  pub(crate) fn format_stamp(&self) -> String {
    format!(
      "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
      self.year, self.month, self.day, self.hour, self.minute, self.second
    )
  }
}
