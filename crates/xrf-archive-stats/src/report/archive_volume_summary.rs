use std::path::PathBuf;

use serde::Serialize;
use xrf_archive::ArchiveDescriptor;

/// One volume of a set, before merging.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveVolumeSummary {
  /// Path of the volume file.
  pub path: PathBuf,
  /// Entries in the volume's name table, directories included.
  pub entries: u64,
  /// Stored bytes of the entries.
  pub size_compressed: u64,
  /// Unpacked bytes of the entries.
  pub size_real: u64,
  /// Volume file modification time in Unix milliseconds, when the filesystem reports one.
  pub modified_at: Option<u64>,
}

impl From<&ArchiveDescriptor> for ArchiveVolumeSummary {
  fn from(descriptor: &ArchiveDescriptor) -> Self {
    Self {
      path: descriptor.path.clone(),
      entries: descriptor.entries as u64,
      size_compressed: descriptor.size_compressed,
      size_real: descriptor.size_real,
      modified_at: descriptor.modified_at,
    }
  }
}
