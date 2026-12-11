use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetRefusal;

/// What a decompile of a whole gamedata came to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDecompileResult {
  /// How many files were written, and how many already held what the gamedata gives.
  pub written: usize,
  pub unchanged: usize,
  /// How many files of the gamedata were left out on purpose.
  pub excluded: usize,
  /// The files edited or deleted since an earlier decompile wrote them and left so, the gamedata still giving what it
  /// gave then.
  pub edited: Vec<XrayLogicalPath>,
  pub refused: Vec<AssetRefusal>,
  /// The files an earlier decompile wrote that the gamedata no longer gives, left in the tree.
  pub orphans: Vec<XrayLogicalPath>,
}

impl GamedataDecompileResult {
  /// How many files somebody has to look at before the tree is the gamedata's whole source.
  pub fn count_findings(&self) -> usize {
    self.refused.len() + self.orphans.len()
  }
}
