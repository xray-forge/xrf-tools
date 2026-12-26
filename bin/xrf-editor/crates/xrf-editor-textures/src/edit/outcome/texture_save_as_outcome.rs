use serde::Serialize;
use xrf_job::JobOutcome;

/// Result of a Save as.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveAsOutcome {
  /// Whether the copy was written, or the run was cancelled with nothing written.
  pub outcome: JobOutcome,
  /// Texture name of the copy.
  pub reference: String,
  /// Paths of the files written on disk, in write order.
  pub written: Vec<String>,
}
