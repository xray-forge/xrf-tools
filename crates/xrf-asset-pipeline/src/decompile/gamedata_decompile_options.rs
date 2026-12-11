use xrf_job::JobHandle;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetExclusion;

/// How a decompile of a whole gamedata runs.
#[derive(Clone, Default)]
pub struct GamedataDecompileOptions {
  pub job: JobHandle,
  /// The version of the tools the record names.
  pub tool: String,
  /// What to leave out; none for what the tree's record says an earlier decompile left out.
  pub excluded: Option<Vec<AssetExclusion>>,
  /// The files to write over whatever was made of them since.
  pub forced: Vec<XrayLogicalPath>,
}
