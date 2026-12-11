use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetRefusal;

/// What a compile of a whole gamedata came to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileResult {
  /// How many files were written, and how many already held what the rawdata gives.
  pub written: usize,
  pub unchanged: usize,
  /// The files of the rawdata that were not compiled.
  pub refused: Vec<AssetRefusal>,
  /// The files of the gamedata no file of the rawdata gives, left where they are.
  pub orphans: Vec<XrayLogicalPath>,
}

impl GamedataCompileResult {
  /// How many files somebody has to look at before the gamedata is what the rawdata gives and nothing else.
  pub fn count_findings(&self) -> usize {
    self.refused.len() + self.orphans.len()
  }
}
