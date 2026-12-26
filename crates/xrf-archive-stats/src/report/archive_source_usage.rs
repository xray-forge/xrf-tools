use serde::Serialize;

use crate::report::archive_measure::ArchiveMeasure;

/// Winning and hidden copies of one source.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSourceUsage {
  /// Path of the volume file or loose root; a mount of several volumes gives one row per volume.
  pub source: String,
  /// Whether the counted copies are loose files; false when nothing was counted.
  pub is_loose: bool,
  /// Copies in this source that win.
  pub wins: ArchiveMeasure,
  /// Copies in this source hidden by a higher-priority source.
  pub hides: ArchiveMeasure,
}
