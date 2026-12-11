use xrf_level::BuildPrjFile;

use crate::compile::level_compile_step::LevelCompileStep;

/// A compile checked and ready to run: its steps in the order they run, and `build.prj` where a step reads it.
pub(crate) struct LevelCompilePlan {
  pub(crate) steps: Vec<LevelCompileStep>,
  pub(crate) project: Option<BuildPrjFile>,
}
