/// Reads of one path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XrayReadTraceEntry {
  /// Number of times the bytes were read from a source.
  pub reads: u64,
  /// Total bytes read, repeated reads included.
  pub bytes: u64,
  /// Bytes the latest read returned. Kept apart from `bytes / reads`, because a write between two reads can change the
  /// length.
  pub size: u64,
}
