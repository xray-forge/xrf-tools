use serde::Serialize;

use crate::report::archive_measure::ArchiveMeasure;

/// Files sharing one extension.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveExtensionUsage {
  /// Extension as spelled, case kept, or `None` for names without one.
  pub extension: Option<String>,
  /// Whether [`xrf_extension::XrayExtension`] knows this extension.
  pub is_declared: bool,
  pub measure: ArchiveMeasure,
  /// Stored bytes, or `None` when any of the files records none, as in a mounted world.
  pub size_compressed: Option<u64>,
}
