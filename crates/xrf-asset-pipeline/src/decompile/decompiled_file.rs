use xrf_vfs::XrayLogicalPath;

/// One file of rawdata a unit of the gamedata gives.
pub(crate) struct DecompiledFile {
  pub(crate) path: XrayLogicalPath,
  pub(crate) bytes: Vec<u8>,
}
