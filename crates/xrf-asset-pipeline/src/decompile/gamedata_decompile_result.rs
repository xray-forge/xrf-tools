use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_vfs::XrayLogicalPath;

use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::AssetTally;

/// Result of a decompile of a whole gamedata.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDecompileResult {
  /// Number of rawdata files each rule gave.
  pub rules: BTreeMap<AssetRule, AssetTally>,
  /// Number of gamedata files left out by the options.
  pub excluded: usize,
  /// Gamedata files kept as they are because their source form would not give them back.
  pub unconverted: Vec<AssetRefusal>,
  /// Parts of converted files that their sources would not give back, each by the file it belongs to.
  pub incomplete: Vec<AssetRefusal>,
  /// Files edited or deleted since an earlier decompile and left so, because the gamedata still gives what it gave
  /// then.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub edited: Vec<XrayLogicalPath>,
  pub refused: Vec<AssetRefusal>,
  /// Files that an earlier decompile wrote and the gamedata no longer gives, left in the tree.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub orphans: Vec<XrayLogicalPath>,
}

impl GamedataDecompileResult {
  /// Returns the number of files that need attention before the tree is the complete source of the gamedata.
  pub fn count_findings(&self) -> usize {
    self.refused.len() + self.incomplete.len() + self.orphans.len()
  }

  /// Sorts each list by path.
  pub(crate) fn sort(&mut self) {
    for refusals in [&mut self.unconverted, &mut self.incomplete, &mut self.refused] {
      refusals.sort_by(|first, second| first.path.cmp(&second.path));
    }

    self.edited.sort_unstable();
  }

  /// Returns the number of files written, over all rules.
  pub fn count_written(&self) -> usize {
    self.rules.values().map(|tally| tally.written).sum()
  }

  /// Returns the number of files that already had the right contents, over all rules.
  pub fn count_unchanged(&self) -> usize {
    self.rules.values().map(|tally| tally.unchanged).sum()
  }
}
