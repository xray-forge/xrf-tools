use std::collections::BTreeSet;

use xrf_vfs::XrayLogicalPath;

use crate::level::level_output::LevelOutput;
use crate::rule::AssetRefusal;

/// The gamedata a level's scene gives.
pub(crate) struct PackedLevel {
  pub(crate) outputs: Vec<LevelOutput>,
  /// The files of rawdata it was compiled from beside its own.
  pub(crate) reads: BTreeSet<XrayLogicalPath>,
  /// What of the scene the build left out.
  pub(crate) incomplete: Vec<AssetRefusal>,
}
