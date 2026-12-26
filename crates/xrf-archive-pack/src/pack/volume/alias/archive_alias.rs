/// A payload already in the current volume that an entry can share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArchiveAlias<L> {
  /// Position of the payload, in the terms of the volume's format.
  pub(crate) location: L,
  pub(crate) size_compressed: u64,
}
