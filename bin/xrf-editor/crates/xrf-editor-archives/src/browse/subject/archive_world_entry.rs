use serde::Serialize;
use xrf_archive_stats::{ArchiveStatisticsEntry, ArchiveWorldStatisticsEntry};
use xrf_vfs::{XrayAsset, XrayAssetContainer, XrayShadowingEntry};

use crate::browse::subject::ArchiveShadowedCopy;

/// One file of a mounted world.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveWorldEntry {
  /// Engine path, in lower case with backslashes. Every read of this world uses it.
  pub name: String,
  /// Location of the winning copy: a file on disk, or an entry of a volume.
  pub container: XrayAssetContainer,
  /// Unpacked size in bytes.
  pub size_real: u64,
  /// Copies of this engine path that no lookup reaches, in mount priority order after the winner.
  pub shadowed: Vec<ArchiveShadowedCopy>,
}

/// Provides the statistics straight from the entry, without converting it first.
impl ArchiveStatisticsEntry for ArchiveWorldEntry {
  fn get_name(&self) -> &str {
    &self.name
  }

  fn get_size_real(&self) -> u64 {
    self.size_real
  }
}

impl ArchiveWorldStatisticsEntry for ArchiveWorldEntry {
  fn get_container(&self) -> &XrayAssetContainer {
    &self.container
  }

  fn list_shadowed(&self) -> impl Iterator<Item = (&XrayAssetContainer, u64)> {
    self.shadowed.iter().map(|copy| (&copy.container, copy.size_real))
  }
}

impl From<XrayShadowingEntry> for ArchiveWorldEntry {
  fn from(entry: XrayShadowingEntry) -> Self {
    let XrayShadowingEntry { entry, shadowed } = entry;

    Self {
      name: entry.asset.get_logical_path().as_str().to_string(),
      size_real: entry.size,
      container: XrayAsset::into_container(entry.asset),
      shadowed: shadowed.into_iter().map(ArchiveShadowedCopy::from).collect(),
    }
  }
}
