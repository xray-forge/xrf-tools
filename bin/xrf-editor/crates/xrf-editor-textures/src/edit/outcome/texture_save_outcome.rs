use serde::Serialize;
use xrf_job::JobOutcome;

/// Result of a texture save.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveOutcome {
  /// Whether the files were written, or the run was cancelled with nothing written.
  pub outcome: JobOutcome,
  /// Paths of the files written.
  pub written: Vec<String>,
}
