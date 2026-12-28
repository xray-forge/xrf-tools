use serde::Serialize;
use xray_level_rawdata::LevelDecompileReport;
use xrf_job::JobOutcome;

/// Outcome of decompiling a level into a scene, with its report once completed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelDecompileResult {
  pub(crate) outcome: JobOutcome,
  pub(crate) report: Option<LevelDecompileReport>,
}
