/// Back-reference that copies `length` bytes from `distance` back.
pub(crate) struct SourceMatch {
  pub(crate) length: usize,
  /// Distance as the decoder counts it, where 0 is the byte produced last.
  pub(crate) distance: usize,
}
