use xrf_collections::HashSet;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::seeded_unit::SeededUnit;
use crate::rule::AssetRefusal;

/// Result of decompiling every unit of a gamedata.
#[derive(Default)]
pub(crate) struct SeededGamedata {
  pub(crate) units: Vec<SeededUnit>,
  /// Parts of converted files that their sources would not give back.
  pub(crate) incomplete: Vec<AssetRefusal>,
  /// Refused units: the file, or a level's directory with every file in it.
  pub(crate) refused: HashSet<XrayLogicalPath>,
}

impl SeededGamedata {
  /// Adds the result of the file `asset`.
  pub(crate) fn push(&mut self, asset: &XrayLogicalPath, unit: SeededUnit) {
    if !unit.refused.is_empty() {
      self.refused.insert(asset.clone());
    }

    self.units.push(unit);
  }
}
