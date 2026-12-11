use xrf_vfs::XrayLogicalPath;

/// One file of gamedata a level's compile gives.
pub(crate) struct LevelOutput {
  pub(crate) path: XrayLogicalPath,
  pub(crate) bytes: Vec<u8>,
}
