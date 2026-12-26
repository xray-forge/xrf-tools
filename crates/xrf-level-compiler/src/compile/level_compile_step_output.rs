use xrf_collections::BTreeMap;

use crate::compile::level_compile_step_run::LevelCompileStepRun;

/// Result of a step's run, and the files it wrote by path in the level's directory.
pub(crate) struct LevelCompileStepOutput {
  pub(crate) run: LevelCompileStepRun,
  pub(crate) files: BTreeMap<String, Vec<u8>>,
}
