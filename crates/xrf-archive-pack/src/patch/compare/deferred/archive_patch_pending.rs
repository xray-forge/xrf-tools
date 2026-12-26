use crate::patch::compare::ArchivePatchSide;

/// Pair of equal size, waiting for a checksum comparison.
pub(crate) struct ArchivePatchPending {
  pub(crate) name: String,
  pub(crate) base: ArchivePatchSide,
  pub(crate) target: ArchivePatchSide,
}
