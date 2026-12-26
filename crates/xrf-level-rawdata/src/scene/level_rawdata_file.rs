use std::path::PathBuf;

/// File of a rawdata tree, held in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelRawdataFile {
  /// Path below the tree's root, starting with `levels`, `objects` or `textures` as in the SDK's `fs.ltx`.
  pub path: PathBuf,
  pub bytes: Vec<u8>,
}
