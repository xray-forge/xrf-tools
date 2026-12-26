use xrf_job::JobHandle;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetPattern;

/// Options of a decompile of a whole gamedata.
#[derive(Clone, Default)]
pub struct GamedataDecompileOptions {
  pub job: JobHandle,
  /// Version of the tools, written to the record.
  pub tool: String,
  /// Files to leave out; `None` for the choice in the tree's record.
  pub excluded: Option<Vec<AssetPattern>>,
  /// Files to keep as they are although a rule has sources for them, a level by its directory; `None` for the choice in
  /// the tree's record.
  pub kept: Option<Vec<AssetPattern>>,
  /// Files to overwrite even if edited since the last decompile.
  pub forced: Vec<XrayLogicalPath>,
}
