use std::path::PathBuf;

use serde::Serialize;
use xrf_archive::{ArchiveDescriptor, ArchiveVolumeFormat};

/// One volume of a set, listed in lookup order.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveResolutionVolume {
  /// Path of the volume file.
  pub path: PathBuf,
  /// Layout of the volume file.
  pub format: ArchiveVolumeFormat,
  /// Number of entries in the volume's name table, before the merge overrides any.
  pub entries: usize,
  /// Total size of the entries as stored, in bytes.
  pub size_compressed: u64,
  /// Total size of the entries unpacked, in bytes.
  pub size_real: u64,
  /// Root the volume unpacks under: the `[header] entry_point` of a `.db` volume without its alias, or the mount prefix
  /// of an `.xrfdb` volume.
  pub output_root_path: PathBuf,
}

impl From<&ArchiveDescriptor> for ArchiveResolutionVolume {
  fn from(volume: &ArchiveDescriptor) -> Self {
    Self {
      entries: volume.entries,
      format: volume.format,
      output_root_path: volume.output_root_path.clone(),
      path: volume.path.clone(),
      size_compressed: volume.size_compressed,
      size_real: volume.size_real,
    }
  }
}
