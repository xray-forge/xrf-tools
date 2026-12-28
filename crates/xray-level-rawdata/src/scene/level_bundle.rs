use xray_level::{LevelFile, LevelVisualsChunk};

/// Compiled bundle (`level`) shared by the steps: the file, and its visuals where it holds any.
pub(crate) struct LevelBundle {
  pub(crate) file: LevelFile,
  pub(crate) visuals: Option<LevelVisualsChunk>,
}
