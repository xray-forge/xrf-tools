use std::time::Duration;

use serde::Serialize;
use xray_level_compiler::{LevelCompileStep, LevelCompileStepReport, RayTraceDevice};
use xrf_job::JobSpan;

/// Timing of one step of a level part, with the device that traced its rays and the spans of its work.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelStepTiming {
  pub step: LevelCompileStep,
  /// Time it took.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Device that traced its rays; `None` when it traced none.
  pub traced_on: Option<RayTraceDevice>,
  /// Spans of its work, in the order they started.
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
