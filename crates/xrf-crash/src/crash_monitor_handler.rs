use std::path::PathBuf;

use xrf_error::XrfResult;

use crate::crash_cause::CrashCause;

/// What a program's monitor does with its crashes. Every call comes from the monitor's one thread.
pub trait CrashMonitorHandler: Send + Sync {
  /// Takes the context the program sent, which replaces the one before.
  fn take_context(&self, context: Vec<u8>);

  /// Returns the file for the dump of a native crash. Its directory is made.
  ///
  /// # Errors
  ///
  /// Returns an error when no dump can be kept; the crash is then not reported.
  fn place_dump(&self) -> XrfResult<PathBuf>;

  /// Reports a native crash after its dump was written or failed. The crashed process waits for this.
  fn report_crash(&self, cause: Option<CrashCause>, dump: XrfResult<PathBuf>);
}
