use std::collections::BTreeMap;

use crate::compile::level_compile_phase::LevelCompilePhase;
use crate::compile::level_compile_step_run::LevelCompileStepRun;

/// What a compile's step ran, the files it wrote by their paths in the level's directory, and its phases, where it
/// times them.
pub(crate) struct LevelCompileStepOutput {
  pub(crate) run: LevelCompileStepRun,
  pub(crate) files: BTreeMap<String, Vec<u8>>,
  pub(crate) phases: Vec<LevelCompilePhase>,
}
