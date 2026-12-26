use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compare::gamedata_difference::GamedataDifference;

/// Result of comparing a gamedata with a reference.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataComparison {
  /// Number of files that are byte for byte the same in both.
  pub identical: usize,
  /// Number of files whose bytes differ but which do the same in the game.
  pub equivalent: usize,
  /// Number of equivalent models that the reference draws with fewer faces at a distance and this gamedata draws whole.
  pub drawn_whole: usize,
  /// Number of files of either tree left out by the options.
  pub excluded: usize,
  pub different: Vec<GamedataDifference>,
  /// Files that only the reference has.
  pub missing: Vec<XrayLogicalPath>,
  /// Files that only the reference has and its game never reads: breakable parts that no breakable places.
  pub unread: Vec<XrayLogicalPath>,
  /// Files that the reference does not have.
  pub extra: Vec<XrayLogicalPath>,
}

impl GamedataComparison {
  /// Returns the number of missing, extra and different files. Unread files do not count.
  pub fn count_findings(&self) -> usize {
    self.different.len() + self.missing.len() + self.extra.len()
  }
}
