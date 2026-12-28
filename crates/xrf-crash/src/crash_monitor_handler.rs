use std::path::PathBuf;

use xrf_error::XrfResult;

use crate::crash_cause::CrashCause;

/// Steps of a program's monitor through its crashes. Every call comes from the monitor's one thread, and the program
/// waits for each, so a call that takes over ten seconds ends the monitor.
pub trait CrashMonitorHandler: Send + Sync {
  /// Takes a message of the program, in the program's own format.
  fn take_message(&self, message: Vec<u8>);

  /// Returns the file for the program's dump, asked for or of a native crash. Its directory is made.
  ///
  /// # Errors
  ///
  /// Returns an error when no dump can be kept.
  fn place_dump(&self) -> XrfResult<PathBuf>;

  /// Takes the dump's file, or the reason there is none.
  fn take_dump(&self, dump: XrfResult<PathBuf>);

  /// Reports a native crash, after its dump was taken.
  fn report_crash(&self, cause: CrashCause);
}
