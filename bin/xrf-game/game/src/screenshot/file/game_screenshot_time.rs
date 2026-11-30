#[cfg(not(windows))]
use std::time::SystemTime;

#[cfg(not(windows))]
use xrf_logging::LogTimestamp;

/// A moment as the machine's clock shows it, to the second: what a screenshot's file name carries, so the player finds
/// it by the time on their own clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotTime {
  /// The year, in full.
  pub year: u16,
  /// The month, 1 to 12.
  pub month: u8,
  /// The day of the month, from 1.
  pub day: u8,
  /// The hour, 0 to 23.
  pub hour: u8,
  /// The minute, 0 to 59.
  pub minute: u8,
  /// The second, 0 to 59.
  pub second: u8,
}

impl GameScreenshotTime {
  /// The moment now on the machine's clock, in its own time zone.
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

  /// The moment now in UTC, as the log stamps it.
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

  /// Its date and time as a file name carries them, sortable and with no colon, which Windows refuses in a name:
  /// `2026-11-30_14-03-22`.
  pub(crate) fn format_stamp(&self) -> String {
    format!(
      "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
      self.year, self.month, self.day, self.hour, self.minute, self.second
    )
  }
}
