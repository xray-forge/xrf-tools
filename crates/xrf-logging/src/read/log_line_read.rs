/// One line read from a log file: where it starts, its text, and whether a line ending closed it or the file ended
/// within it, as where its writer is still writing or died mid-write.
pub(crate) struct LogLineRead {
  /// Where the line starts in the file.
  pub(crate) start: u64,
  /// Its text, its line ending left off.
  pub(crate) text: String,
  /// Whether a line ending closed it.
  pub(crate) is_ended: bool,
}
