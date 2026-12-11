use std::path::PathBuf;

/// One file of a rawdata tree a decompiled level gives, held in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelRawdataFile {
  /// Its path below the tree's root, where the SDK's `fs.ltx` puts its kind: `levels`, `objects` or `textures`.
  pub path: PathBuf,
  pub bytes: Vec<u8>,
}
