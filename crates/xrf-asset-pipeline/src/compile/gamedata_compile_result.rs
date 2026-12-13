use std::collections::BTreeMap;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compile::gamedata_compile_timings::GamedataCompileTimings;
use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::AssetTally;

/// What a compile of a whole gamedata came to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileResult {
  /// How many files of gamedata each rule gave.
  pub rules: BTreeMap<AssetRule, AssetTally>,
  /// The files of the rawdata that were not compiled, and the files of the gamedata their directory did not give.
  pub refused: Vec<AssetRefusal>,
  /// What of a converted file's sources the file was compiled without, each by the file it would be in.
  pub incomplete: Vec<AssetRefusal>,
  /// The files of the gamedata no file of the rawdata gives, left where they are.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub orphans: Vec<XrayLogicalPath>,
  /// The files of the gamedata no file of the rawdata gives, deleted by a compile asked to clean.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub removed: Vec<XrayLogicalPath>,
  /// The units the compile was not asked to build though what they were built from or gave changed, each with what.
  /// The next compile of everything builds them.
  pub stale: Vec<AssetRefusal>,
  /// The game spawns written over another, with which no game saved on the one before loads.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub replaced_spawns: Vec<XrayLogicalPath>,
  /// Where the compile's time went.
  pub timings: GamedataCompileTimings,
}

impl GamedataCompileResult {
  /// How many files somebody has to look at before the gamedata is what the rawdata gives and nothing else.
  pub fn count_findings(&self) -> usize {
    self.refused.len() + self.incomplete.len() + self.orphans.len() + self.stale.len()
  }

  /// How many files were written, whatever the rule.
  pub fn count_written(&self) -> usize {
    self.rules.values().map(|tally| tally.written).sum()
  }

  /// How many files already held what the rawdata gives, whatever the rule.
  pub fn count_unchanged(&self) -> usize {
    self.rules.values().map(|tally| tally.unchanged).sum()
  }

  /// How many files units an earlier compile left up to date gave, whatever the rule.
  pub fn count_current(&self) -> usize {
    self.rules.values().map(|tally| tally.current).sum()
  }
}
