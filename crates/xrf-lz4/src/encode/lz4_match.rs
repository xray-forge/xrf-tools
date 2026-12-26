/// Bytes repeated from earlier in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lz4Match {
  pub(crate) length: usize,
  /// Distance back to the repeated bytes, at least 1.
  pub(crate) distance: usize,
}
