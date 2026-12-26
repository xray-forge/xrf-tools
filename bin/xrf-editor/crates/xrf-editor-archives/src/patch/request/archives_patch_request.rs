use serde::{Deserialize, Serialize};
use xrf_archive_pack::ArchivePatchConfig;

/// Request to compare two trees or to publish their difference as a patch.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchivesPatchRequest {
  /// Patching configuration, with the compared trees and the output.
  pub config: ArchivePatchConfig,
  /// Whether an existing output may be overwritten. A comparison ignores it, because it writes nothing.
  pub is_forced: bool,
  /// Whether to compare payloads byte by byte when their checksums match.
  pub is_verifying_payload: bool,
}
