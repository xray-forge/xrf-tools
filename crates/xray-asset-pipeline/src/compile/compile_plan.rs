use xrf_collections::{BTreeMap, HashSet};
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::level::LevelPaths;
use crate::rule::{AssetRefusal, AssetRule, AssetUnit};
use crate::tree::AssetTree;

/// Units of a rawdata tree to compile, gathered before any file is read.
#[derive(Default)]
pub(crate) struct CompilePlan {
  /// Units that compile into one file each, ordered by that file.
  pub(crate) units: Vec<CompileUnit>,
  /// Levels to compile, ordered by name.
  pub(crate) levels: Vec<CompileUnit>,
  /// Game spawns to build once the levels are compiled.
  pub(crate) spawns: Vec<CompileUnit>,
  pub(crate) refused: Vec<AssetRefusal>,
  /// Every gamedata file the tree gives. Files of refused units are included, so an earlier build of one is not an
  /// orphan.
  pub(crate) assets: HashSet<XrayLogicalPath>,
}

impl CompilePlan {
  /// Creates the plan of `source`. A unit is refused whole when one of its files is ambiguous, and so are two units
  /// that give one file.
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

  /// Returns the number of units to compile.
  pub(crate) fn count(&self) -> usize {
    self.units.len() + self.levels.len() + self.spawns.len()
  }

  /// Returns every unit in the order it is compiled.
  pub(crate) fn list(&self) -> impl Iterator<Item = &CompileUnit> {
    self.units.iter().chain(&self.levels).chain(&self.spawns)
  }

  /// Returns a refusal when the files of `level` cannot be its scene.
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
