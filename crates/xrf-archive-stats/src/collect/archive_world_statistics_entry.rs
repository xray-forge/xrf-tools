use xrf_vfs::XrayAssetContainer;

use crate::collect::archive_statistics_entry::ArchiveStatisticsEntry;

/// Winning entry of a mounted world, with the copies it hides.
pub trait ArchiveWorldStatisticsEntry: ArchiveStatisticsEntry {
  /// Returns the loose root or volume holding the winning copy.
  fn get_container(&self) -> &XrayAssetContainer;

  /// Lists the hidden copies of this engine path, each with its unpacked size. They must be files.
  fn list_shadowed(&self) -> impl Iterator<Item = (&XrayAssetContainer, u64)>;
}
