use serde::Serialize;

use crate::report::archive_measure::ArchiveMeasure;

/// Files under one top-level directory.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDirectoryUsage {
  /// First path segment, or `None` for files at the root.
  pub directory: Option<String>,
  pub measure: ArchiveMeasure,
  /// Stored bytes, or `None` when any of the files records none, as in a mounted world.
  pub size_compressed: Option<u64>,
}
