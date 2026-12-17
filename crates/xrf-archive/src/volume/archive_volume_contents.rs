use crate::volume::{ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor};

/// One volume as its reader returns it: what describes the volume, and its entries in name table order, which the
/// project merges and then owns alone ([`crate::ArchiveProject::from_volumes`]).
#[derive(Debug)]
pub struct ArchiveVolumeContents {
  /// What describes the volume: its file, entry point and totals.
  pub descriptor: ArchiveDescriptor,
  /// The volume's rows in name table order, which is the order the merge registers them in.
  pub entries: Vec<ArchiveFileDescriptor>,
  /// How the volume's LZ4 entries are cut into blocks; the default one for a volume without any.
  pub blocks: ArchiveBlockTable,
}
