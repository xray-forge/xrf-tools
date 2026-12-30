use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_vfs::XrayLogicalPath;

use crate::compile::gamedata_compile_timings::GamedataCompileTimings;
use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::AssetTally;

/// Result of a compile of a whole gamedata.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileResult {
  /// Number of gamedata files each rule gave.
  pub rules: BTreeMap<AssetRule, AssetTally>,
  /// Rawdata files that were not compiled, and gamedata files that their directory did not give.
  pub refused: Vec<AssetRefusal>,
  /// Parts of the sources that a file was compiled without, each by the file it would be in.
  pub incomplete: Vec<AssetRefusal>,
  /// Gamedata files that no rawdata file gives, left in place.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub orphans: Vec<XrayLogicalPath>,
  /// Gamedata files that no rawdata file gives, deleted because the options asked to clean.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub removed: Vec<XrayLogicalPath>,
  /// Units out of date but not selected to be built, each with what changed. The next compile of everything builds
  /// them.
  pub stale: Vec<AssetRefusal>,
  /// Game spawns that replaced another one. Games saved with the old spawn no longer load.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub replaced_spawns: Vec<XrayLogicalPath>,
  /// Time spent per rule and per level part.
  pub timings: GamedataCompileTimings,
}

impl GamedataCompileResult {
  /// Returns the number of files that need attention before the gamedata is exactly what the rawdata gives.
  pub fn count_findings(&self) -> usize {
    self.refused.len() + self.incomplete.len() + self.orphans.len() + self.stale.len()
  }

  /// Returns the number of files written, over all rules.
  pub fn count_written(&self) -> usize {
    self.rules.values().map(|tally| tally.written).sum()
  }

  /// Returns the number of files that already had the right contents, over all rules.
  pub fn count_unchanged(&self) -> usize {
    self.rules.values().map(|tally| tally.unchanged).sum()
  }

  /// Returns the number of files of units left up to date, over all rules.
  pub fn count_current(&self) -> usize {
    self.rules.values().map(|tally| tally.current).sum()
  }
}
