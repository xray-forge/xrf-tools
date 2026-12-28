use std::path::PathBuf;

use xrf_error::XrfResult;

use crate::crash_cause::CrashCause;

/// Steps of a program's monitor through its crashes. Every call comes from the monitor's one thread, and the program
/// waits for each, so a call that takes over ten seconds ends the monitor.
pub trait CrashMonitorHandler: Send + Sync {
  /// Takes a message of the program, in the program's own format.
  fn take_message(&self, message: Vec<u8>);

  /// Reports a native crash. Its dump follows, and may end the monitor, so save what is known now.
  fn report_crash(&self, cause: CrashCause);

  /// Returns the file for the program's next dump: of the crash just reported if `is_crash`, else one it asked for. The
  /// file's directory is made.
  ///
  /// # Errors
  ///
  /// Returns an error when no dump can be kept.
  fn place_dump(&self, is_crash: bool) -> XrfResult<PathBuf>;

  /// Takes the dump's file, or the reason there is none.
  fn take_dump(&self, dump: XrfResult<PathBuf>);
}
