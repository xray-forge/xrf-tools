use crate::volume::{ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor};

/// One volume as its reader returns it, ready for [`crate::ArchiveProject::from_volumes`].
#[derive(Debug)]
pub struct ArchiveVolumeContents {
  /// File, mount prefix and totals of the volume.
  pub descriptor: ArchiveDescriptor,
  /// Rows in name table order, in which the project merges them.
  pub entries: Vec<ArchiveFileDescriptor>,
  /// Blocks of the LZ4 entries; the default for a volume without any.
  pub blocks: ArchiveBlockTable,
}
