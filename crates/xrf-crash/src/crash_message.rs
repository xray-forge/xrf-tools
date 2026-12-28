/// Messages from the client to the monitor, beside the crash requests of `minidumper`.
pub(crate) struct CrashMessage;

impl CrashMessage {
  /// Part of the context, in order.
  pub(crate) const CONTEXT_PART: u32 = 0;
  /// End of the context, whose parts replace the one before.
  pub(crate) const CONTEXT_END: u32 = 1;
  /// File the next dump is written to, as UTF-8.
  pub(crate) const DUMP_FILE: u32 = 2;
  /// Cause of the native crash whose dump is asked for next.
  pub(crate) const CAUSE: u32 = 3;

  /// Largest part of a context, in bytes. The monitor reads each message in one piece, so it must fit a socket's
  /// buffer, 8 KiB on macOS.
  pub(crate) const PART_SIZE: usize = 4_096;
}
