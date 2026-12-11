/// What writing a file came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssetWrite {
  Written,
  /// It already held the same bytes, and was left alone.
  Unchanged,
}
