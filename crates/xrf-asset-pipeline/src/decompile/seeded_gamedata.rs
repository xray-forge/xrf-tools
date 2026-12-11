use xrf_collections::HashSet;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::seeded_unit::SeededUnit;
use crate::rule::AssetRefusal;

/// What a decompile made of every unit of a gamedata.
#[derive(Default)]
pub(crate) struct SeededGamedata {
  pub(crate) units: Vec<SeededUnit>,
  /// What the sources of a converted file would not give back of it.
  pub(crate) incomplete: Vec<AssetRefusal>,
  /// Each unit refused, by its file or its level's directory and every file of that.
  pub(crate) refused: HashSet<XrayLogicalPath>,
}

impl SeededGamedata {
  /// Adds what was made of the file `asset`.
  pub(crate) fn push(&mut self, asset: &XrayLogicalPath, unit: SeededUnit) {
    if !unit.refused.is_empty() {
      self.refused.insert(asset.clone());
    }

    self.units.push(unit);
  }
}
