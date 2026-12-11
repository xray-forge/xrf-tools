use xrf_vfs::XrayLogicalPath;

use crate::record::RawdataFile;
use crate::tree::AssetWrite;

/// One file of rawdata that holds what the gamedata gives.
pub(crate) struct SeededFile {
  pub(crate) path: XrayLogicalPath,
  pub(crate) file: RawdataFile,
  pub(crate) write: AssetWrite,
}
