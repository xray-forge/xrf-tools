/// A payload already in the current volume that an entry can share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArchiveAlias<L> {
  /// Where it lies, as the volume's format says.
  pub(crate) location: L,
  pub(crate) size_compressed: u64,
}
