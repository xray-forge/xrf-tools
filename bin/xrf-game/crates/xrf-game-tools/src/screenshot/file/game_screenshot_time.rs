/// Machine clock time to the second, for screenshot file names.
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
  /// Reads the current time in the machine's time zone.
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

  /// Reads the current time in the machine's time zone.
  #[cfg(unix)]
  #[expect(unsafe_code, reason = "reads the local time through the C library")]
  pub(crate) fn read_local() -> Self {
    // SAFETY: `time` takes a null pointer, and a zeroed `tm` is valid: numbers and a null zone name. `localtime_r` only
    // writes the `tm` it is given.
    let local: libc::tm = unsafe {
      let now: libc::time_t = libc::time(std::ptr::null_mut());
      let mut local: libc::tm = std::mem::zeroed();

      libc::localtime_r(&raw const now, &raw mut local);

      local
    };

    Self {
      year: (local.tm_year + 1900) as u16,
      month: (local.tm_mon + 1) as u8,
      day: local.tm_mday as u8,
      hour: local.tm_hour as u8,
      minute: local.tm_min as u8,
      second: local.tm_sec as u8,
    }
  }

  /// Formats the date and time for a file name as `2026-11-30_14-03-22`, sortable and without colons, which Windows
  /// refuses.
  pub(crate) fn format_stamp(&self) -> String {
    format!(
      "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
      self.year, self.month, self.day, self.hour, self.minute, self.second
    )
  }
}
