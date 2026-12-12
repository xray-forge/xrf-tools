use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compare::gamedata_difference::GamedataDifference;

/// How one gamedata stands to the one it is held to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataComparison {
  /// How many files are the same in both, byte for byte.
  pub identical: usize,
  /// How many files have other bytes and yet do the same in the game.
  pub equivalent: usize,
  /// How many of them are models the reference draws with fewer faces at a distance, where this gamedata's are
  /// drawn whole.
  pub drawn_whole: usize,
  /// How many files of either were left out on purpose.
  pub excluded: usize,
  pub different: Vec<GamedataDifference>,
  /// The files only the reference holds.
  pub missing: Vec<XrayLogicalPath>,
  /// The files only the reference holds that the game never reads of it: breakable parts no breakable places.
  pub unread: Vec<XrayLogicalPath>,
  /// The files the reference does not hold.
  pub extra: Vec<XrayLogicalPath>,
}

impl GamedataComparison {
  /// How many files keep the two from being the same; a file the game never reads is none.
  pub fn count_findings(&self) -> usize {
    self.different.len() + self.missing.len() + self.extra.len()
  }
}
