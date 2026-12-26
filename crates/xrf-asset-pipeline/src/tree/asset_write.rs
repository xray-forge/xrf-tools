/// Result of writing a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssetWrite {
  Written,
  /// The file already had the same bytes and was not written.
  Unchanged,
}
