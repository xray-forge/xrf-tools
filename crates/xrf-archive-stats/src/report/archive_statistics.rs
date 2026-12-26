use serde::Serialize;
use xrf_archive::ArchiveProject;

use crate::collect::archive_origins_collector::ArchiveOriginsCollector;
use crate::collect::archive_statistics_collector::ArchiveStatisticsCollector;
use crate::collect::archive_world_statistics_entry::ArchiveWorldStatisticsEntry;
use crate::report::archive_compression::ArchiveCompression;
use crate::report::archive_directory_usage::ArchiveDirectoryUsage;
use crate::report::archive_extension_usage::ArchiveExtensionUsage;
use crate::report::archive_largest_entry::ArchiveLargestEntry;
use crate::report::archive_origins::ArchiveOrigins;
use crate::report::archive_overview::ArchiveOverview;
use crate::report::archive_size_band::ArchiveSizeBand;
use crate::report::archive_volume_summary::ArchiveVolumeSummary;

/// Breakdown of a volume set or a mounted world.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveStatistics {
  pub overview: ArchiveOverview,
  /// One row per extension, largest unpacked total first.
  pub extensions: Vec<ArchiveExtensionUsage>,
  /// One row per top-level directory, largest unpacked total first.
  pub directories: Vec<ArchiveDirectoryUsage>,
  /// Non-empty size bands, ascending.
  pub sizes: Vec<ArchiveSizeBand>,
  /// Up to twenty largest files, largest first, equal sizes by name.
  pub largest: Vec<ArchiveLargestEntry>,
  /// Compression totals, or `None` unless every file has a stored size; always `None` for a world.
  pub compression: Option<ArchiveCompression>,
  /// One row per volume in merge order, or `None` for a world.
  pub volumes: Option<Vec<ArchiveVolumeSummary>>,
  /// Sources the files come from, and the copies the search order hides.
  pub origins: ArchiveOrigins,
}

impl ArchiveStatistics {
  /// Breaks down a volume set.
  pub fn of_volumes(project: &ArchiveProject) -> Self {
    ArchiveStatisticsCollector::collect(project.list_files()).into_report(
      project.list_archives().len() as u64,
      Some(project.list_archives().iter().map(ArchiveVolumeSummary::from).collect()),
      ArchiveOriginsCollector::collect_volumes(project),
    )
  }

  /// Breaks down a mounted world, given one winning entry per engine path.
  ///
  /// `mounts` only sets the source count of the overview. `sources` lists loose roots and single volumes in search
  /// priority order, so a mount of several volumes has several entries there.
  pub fn of_world<E: ArchiveWorldStatisticsEntry>(entries: &[E], mounts: &[String], sources: &[String]) -> Self {
    ArchiveStatisticsCollector::collect(entries.iter()).into_report(
      mounts.len() as u64,
      None,
      ArchiveOriginsCollector::collect_world(entries, sources),
    )
  }
}
