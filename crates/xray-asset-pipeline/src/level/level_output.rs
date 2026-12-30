use xrf_vfs::XrayLogicalPath;

/// Gamedata file given by a level's compile.
pub(crate) struct LevelOutput {
  pub(crate) path: XrayLogicalPath,
  pub(crate) bytes: Vec<u8>,
}
