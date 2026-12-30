use xray_level::BuildPrjFile;

use crate::compile::level_compile_step::LevelCompileStep;

/// Checked compile: its steps in run order, and `build.prj` when a step reads it.
pub(crate) struct LevelCompilePlan {
  pub(crate) steps: Vec<LevelCompileStep>,
  pub(crate) project: Option<BuildPrjFile>,
}
