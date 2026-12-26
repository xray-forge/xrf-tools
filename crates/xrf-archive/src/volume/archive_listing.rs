use std::path::PathBuf;

use crate::volume::{ArchiveBlockTable, ArchiveFileDescriptor};

/// Mount prefix and entries read from a volume of either format.
pub(crate) struct ArchiveListing {
  pub(crate) mount_prefix: String,
  pub(crate) output_root_path: PathBuf,
  pub(crate) entries: Vec<ArchiveFileDescriptor>,
  pub(crate) blocks: ArchiveBlockTable,
}
