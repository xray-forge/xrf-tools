use crate::volume::{ArchiveDescriptor, ArchiveFileDescriptor};

/// One volume as its reader returns it: what describes the volume, and its entries in name table order, which the
/// project merges and then owns alone.
#[derive(Debug)]
pub(crate) struct ArchiveVolumeContents {
  pub(crate) descriptor: ArchiveDescriptor,
  pub(crate) entries: Vec<ArchiveFileDescriptor>,
}
