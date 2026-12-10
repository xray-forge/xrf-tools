//! What a report answers for entries no caller in this workspace supplies, but the traits admit.

use std::path::PathBuf;

use xrf_vfs::XrayAssetContainer;

use crate::collect::archive_statistics_entry::ArchiveStatisticsEntry;
use crate::collect::archive_world_statistics_entry::ArchiveWorldStatisticsEntry;
use crate::report::archive_statistics::ArchiveStatistics;

struct CustomEntry {
  name: &'static str,
  size_compressed: Option<u64>,
  is_directory: bool,
  container: XrayAssetContainer,
}

impl CustomEntry {
  fn new(name: &'static str, size_compressed: Option<u64>, is_directory: bool) -> Self {
    Self {
      name,
      size_compressed,
      is_directory,
      container: XrayAssetContainer::Archive {
        path: PathBuf::from("C:/game/db/configs.db0"),
      },
    }
  }
}

impl ArchiveStatisticsEntry for CustomEntry {
  fn get_name(&self) -> &str {
    self.name
  }

  fn get_size_real(&self) -> u64 {
    100
  }

  fn get_size_compressed(&self) -> Option<u64> {
    self.size_compressed
  }

  fn is_directory(&self) -> bool {
    self.is_directory
  }
}

impl ArchiveWorldStatisticsEntry for CustomEntry {
  fn get_container(&self) -> &XrayAssetContainer {
    &self.container
  }

  fn list_shadowed(&self) -> impl Iterator<Item = (&XrayAssetContainer, u64)> {
    std::iter::empty()
  }
}

#[test]
fn compression_is_reported_only_while_every_file_supplies_a_stored_size() {
  let complete: ArchiveStatistics =
    ArchiveStatistics::of_world(&[CustomEntry::new("configs\\system.ltx", Some(40), false)], &[], &[]);
  let mixed: ArchiveStatistics = ArchiveStatistics::of_world(
    &[
      CustomEntry::new("configs\\system.ltx", Some(40), false),
      CustomEntry::new("configs\\misc.ltx", None, false),
    ],
    &[],
    &[],
  );

  assert_eq!(
    complete.compression.map(|compression| compression.size_compressed),
    Some(40)
  );
  assert_eq!(
    mixed.compression, None,
    "40 bytes stored would pass for what all 200 compress to"
  );
}

#[test]
fn a_directory_is_counted_as_one_and_comes_from_no_source() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_world(
    &[
      CustomEntry::new("configs\\system.ltx", None, false),
      CustomEntry::new("configs\\", None, true),
    ],
    &[],
    &[],
  );

  assert_eq!(statistics.overview.directories, 1);
  assert_eq!(statistics.overview.total.files, 1);
  assert_eq!(statistics.origins.archived.files, 1);
  assert_eq!(statistics.origins.sources[0].wins.files, 1);
}
