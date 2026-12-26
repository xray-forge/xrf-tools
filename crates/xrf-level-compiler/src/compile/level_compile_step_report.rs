use std::time::Duration;

use serde::Serialize;
use xrf_job::JobSpan;

use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compile_step_run::LevelCompileStepRun;

/// Report of one compile step.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCompileStepReport {
  pub step: LevelCompileStep,
  /// Run time of the step.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  pub run: LevelCompileStepRun,
  /// Timed spans of the step's work in start order; parallel spans can add up to more than `duration`.
  pub phases: Vec<JobSpan>,
}
