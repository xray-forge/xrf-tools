use std::time::Duration;

use serde::Serialize;
use xrf_job::JobSpan;

use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compile_step_run::LevelCompileStepRun;

/// One step a compile ran.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCompileStepReport {
  pub step: LevelCompileStep,
  /// How long it ran.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  pub run: LevelCompileStepRun,
  /// The spans of its work, in the order they started, where it times them: the geometry's, the light's and the AI
  /// map's. Spans run side by side, so they may add up to more than the step.
  pub phases: Vec<JobSpan>,
}
