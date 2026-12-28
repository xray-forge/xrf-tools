/// Messages from the client to the monitor, beside the crash requests of `minidumper`.
pub(crate) struct CrashMessage;

impl CrashMessage {
  /// Part of a message of the program, in order.
  pub(crate) const PART: u32 = 0;
  /// End of a message of the program.
  pub(crate) const END: u32 = 1;
  /// Cause of the native crash whose dump is asked for next. A dump the program asks for itself has none.
  pub(crate) const CAUSE: u32 = 2;

  /// Largest part of a message, in bytes. The monitor reads each in one piece, so it must fit a socket's buffer, 8 KiB
  /// on macOS.
  pub(crate) const PART_SIZE: usize = 4_096;
}
