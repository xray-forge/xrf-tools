use std::collections::BTreeMap;

use xrf_collections::HashSet;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::rule::{AssetRefusal, AssetUnit};
use crate::tree::AssetTree;

/// What a compile of a rawdata tree is to do: its files gathered into units, before any is read.
#[derive(Default)]
pub(crate) struct CompilePlan {
  /// The units to compile, in the order of the files they give.
  pub(crate) units: Vec<CompileUnit>,
  pub(crate) refused: Vec<AssetRefusal>,
  /// Every gamedata file the tree speaks for. One whose unit is refused is among them, as an earlier build of it is no
  /// orphan: the refusal settles it.
  pub(crate) assets: HashSet<XrayLogicalPath>,
}

impl CompilePlan {
  /// The plan of `source`. A unit with a file that cannot be told from another is refused whole, and so are two units
  /// giving one file.
  pub(crate) fn of(source: &AssetTree) -> Self {
    let mut plan: Self = Self::default();
    let mut units: BTreeMap<AssetUnit, Vec<XrayLogicalPath>> = BTreeMap::new();
    let mut blocked: HashSet<XrayLogicalPath> = HashSet::default();

    for path in source.list_files() {
      match AssetUnit::of_rawdata(path) {
        Ok(unit) => {
          if let Some(refusal) = source.find_ambiguity(path) {
            plan.refused.push(refusal.clone());
            blocked.insert(unit.asset.clone());
          }

          if !plan.assets.insert(unit.asset.clone()) && !units.contains_key(&unit) {
            plan.refused.push(AssetRefusal::new(
              &unit.asset,
              "the tree holds it both as a file and as a directory, and only one can be its source",
            ));
            blocked.insert(unit.asset.clone());
          }

          units.entry(unit).or_default().push(path.clone());
        }
        Err(refusal) => {
          plan.assets.insert(path.clone());
          plan.refused.push(refusal);
        }
      }
    }

    plan.units = units
      .into_iter()
      .filter(|(unit, _)| !blocked.contains(&unit.asset))
      .map(|(unit, files)| CompileUnit { unit, files })
      .collect();

    plan
  }
}
