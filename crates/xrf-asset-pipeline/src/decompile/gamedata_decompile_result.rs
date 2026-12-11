use std::collections::BTreeMap;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::AssetTally;

/// What a decompile of a whole gamedata came to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDecompileResult {
  /// How many files of rawdata each rule gave.
  pub rules: BTreeMap<AssetRule, AssetTally>,
  /// How many files of the gamedata were left out on purpose.
  pub excluded: usize,
  /// The files of the gamedata kept as they are though a rule has a form for them, as it would not give their bytes
  /// back.
  pub unconverted: Vec<AssetRefusal>,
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

  /// How many files were written, whatever the rule.
  pub fn count_written(&self) -> usize {
    self.rules.values().map(|tally| tally.written).sum()
  }

  /// How many files already held what the gamedata gives, whatever the rule.
  pub fn count_unchanged(&self) -> usize {
    self.rules.values().map(|tally| tally.unchanged).sum()
  }
}
