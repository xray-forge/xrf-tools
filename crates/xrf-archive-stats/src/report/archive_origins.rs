use serde::Serialize;

use crate::report::archive_measure::ArchiveMeasure;
use crate::report::archive_source_usage::ArchiveSourceUsage;

/// Sources the files come from, and the copies the search order hides.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOrigins {
  /// Winning files that are loose on disk.
  pub loose: ArchiveMeasure,
  /// Winning files inside volumes.
  pub archived: ArchiveMeasure,
  /// Hidden copies across every source.
  pub hidden: ArchiveMeasure,
  /// One row per source in search priority order, followed by any source the caller did not list, by name.
  pub sources: Vec<ArchiveSourceUsage>,
}
