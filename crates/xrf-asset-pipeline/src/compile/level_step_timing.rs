use std::time::Duration;

use serde::Serialize;
use xrf_job::JobSpan;
use xrf_level_compiler::{LevelCompileStep, LevelCompileStepReport, RayTraceDevice};

/// How long one step of a level's part ran, where its rays were traced, and the spans of its work: its report without
/// what the step made.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelStepTiming {
  pub step: LevelCompileStep,
  /// How long it ran.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// What traced its rays, none where it traced none.
  pub traced_on: Option<RayTraceDevice>,
  /// The spans of its work, in the order they started.
  pub phases: Vec<JobSpan>,
}

impl From<LevelCompileStepReport> for LevelStepTiming {
  fn from(report: LevelCompileStepReport) -> Self {
    Self {
      step: report.step,
      duration: report.duration,
      traced_on: report.run.get_traced_on().cloned(),
      phases: report.phases,
    }
  }
}
