use serde::Serialize;

use crate::compile::level_compile_step_report::LevelCompileStepReport;

/// Report of a level's compile.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCompileReport {
  /// Level's directory, or the name given with sources in memory.
  pub level: String,
  /// Steps that ran, in order.
  pub steps: Vec<LevelCompileStepReport>,
}
