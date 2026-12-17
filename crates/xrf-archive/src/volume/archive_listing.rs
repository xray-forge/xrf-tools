use std::path::PathBuf;

use crate::volume::{ArchiveBlockTable, ArchiveFileDescriptor};

/// What a volume's own tables declare, the same from either format: where it mounts and what it holds.
pub(crate) struct ArchiveListing {
  pub(crate) mount_prefix: String,
  pub(crate) output_root_path: PathBuf,
  pub(crate) entries: Vec<ArchiveFileDescriptor>,
  pub(crate) blocks: ArchiveBlockTable,
}
