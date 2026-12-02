/// Line read from a log file: its offset, its text and whether a line ending closed it.
pub(crate) struct LogLineRead {
  /// Byte offset of the line start.
  pub(crate) start: u64,
  /// Text without its line ending.
  pub(crate) text: String,
  /// Whether a line ending closed it.
  pub(crate) is_ended: bool,
}
