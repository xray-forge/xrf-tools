use std::collections::BTreeMap;

use xrf_collections::HashSet;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::level::LevelPaths;
use crate::rule::{AssetRefusal, AssetRule, AssetUnit};
use crate::tree::AssetTree;

/// What a compile of a rawdata tree is to do: its files gathered into units, before any is read.
#[derive(Default)]
pub(crate) struct CompilePlan {
  /// The units to compile into one file each, in the order of those files.
  pub(crate) units: Vec<CompileUnit>,
  /// The levels to compile, in the order of their names.
  pub(crate) levels: Vec<CompileUnit>,
  /// The spawns to build once the levels are compiled.
  pub(crate) spawns: Vec<CompileUnit>,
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
              "the tree holds it in two forms, and only one can be meant",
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

    for unit in units.keys().filter(|unit| unit.rule == AssetRule::Level) {
      if let Some(refusal) = Self::refuse_level(source, &unit.asset) {
        plan.refused.push(refusal);
        blocked.insert(unit.asset.clone());
      }
    }

    for (unit, files) in units {
      if blocked.contains(&unit.asset) {
        continue;
      }

      match unit.rule {
        AssetRule::Level => &mut plan.levels,
        AssetRule::GameSpawn => &mut plan.spawns,
        AssetRule::Kept | AssetRule::Model | AssetRule::Particles | AssetRule::Spawn => &mut plan.units,
      }
      .push(CompileUnit { unit, files });
    }

    plan
  }

  /// How many units the plan compiles.
  pub(crate) fn count(&self) -> usize {
    self.units.len() + self.levels.len() + self.spawns.len()
  }

  /// Every unit the plan compiles, in the order they are to be.
  pub(crate) fn list(&self) -> impl Iterator<Item = &CompileUnit> {
    self.units.iter().chain(&self.levels).chain(&self.spawns)
  }

  /// Why the files of `level` cannot be its scene, if they cannot.
  fn refuse_level(source: &AssetTree, level: &XrayLogicalPath) -> Option<AssetRefusal> {
    let file: XrayLogicalPath = LevelPaths::get_level_file(level).ok()?;
    let scene: XrayLogicalPath = LevelPaths::get_scene(level).ok()?;

    if source.find(&file).is_some() {
      Some(AssetRefusal::new(
        level,
        "the tree holds it both as it is and as its scene, and only one can be meant",
      ))
    } else if source.find(&scene).is_none() {
      Some(AssetRefusal::new(
        level,
        format!("the tree holds parts or objects of its scene, but no {scene}"),
      ))
    } else {
      None
    }
  }
}
