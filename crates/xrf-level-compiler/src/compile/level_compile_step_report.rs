use std::time::Duration;

use serde::Serialize;

use crate::compile::level_compile_phase::LevelCompilePhase;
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
  /// Its phases in order, where it times them: the geometry's and the light's.
  pub phases: Vec<LevelCompilePhase>,
}
