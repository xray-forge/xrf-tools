use serde::Serialize;
use xrf_job::JobOutcome;
use xrf_level_rawdata::LevelDecompileReport;

/// Outcome of decompiling a level into a scene, with its report once completed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelDecompileResult {
  pub(crate) outcome: JobOutcome,
  pub(crate) report: Option<LevelDecompileReport>,
}
