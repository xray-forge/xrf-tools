use serde::Serialize;
use xray_level_compiler::LevelCompileReport;
use xray_level_rawdata::LevelBuildReport;
use xrf_job::JobOutcome;

/// Outcome of a scene's build and optional compile, with the report of each that finished.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelBuildResult {
  pub(crate) outcome: JobOutcome,
  pub(crate) report: Option<LevelBuildReport>,
  pub(crate) compile: Option<LevelCompileReport>,
}
