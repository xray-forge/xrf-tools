use xrf_vfs::XrayLogicalPath;

/// Rawdata file made from a unit of the gamedata.
pub(crate) struct DecompiledFile {
  pub(crate) path: XrayLogicalPath,
  pub(crate) bytes: Vec<u8>,
}
