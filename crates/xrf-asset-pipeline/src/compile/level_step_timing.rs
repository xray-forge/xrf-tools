use std::time::Duration;

use serde::Serialize;
use xrf_level_compiler::{LevelCompilePhase, LevelCompileStep, LevelCompileStepReport};

/// How long one step of a level's part ran, where its rays were traced, and its phases: its report without what the
/// step made.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelStepTiming {
  pub step: LevelCompileStep,
  /// How long it ran.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// The GPU that traced its rays, none where the CPU did or it traced none.
  pub gpu: Option<String>,
  pub phases: Vec<LevelCompilePhase>,
}

impl From<LevelCompileStepReport> for LevelStepTiming {
  fn from(report: LevelCompileStepReport) -> Self {
    Self {
      step: report.step,
      duration: report.duration,
      gpu: report.run.get_gpu().map(str::to_owned),
      phases: report.phases,
    }
  }
}
