use serde::{Deserialize, Serialize};
use xrf_archive_pack::ArchivePackConfig;

/// Request to pack a tree into archive volumes.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchivesPackRequest {
  /// Packing configuration, with the source and the output.
  pub config: ArchivePackConfig,
  /// Whether an existing output may be overwritten.
  pub is_forced: bool,
}
