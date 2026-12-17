/// Bytes repeated from earlier in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lz4Match {
  pub(crate) length: usize,
  /// How far back they lie, at least one.
  pub(crate) distance: usize,
}
