use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::gamedata_targets::GamedataTargets;
use crate::level::LevelPaths;
use crate::rule::{AssetRule, AssetUnit};
use crate::spawn::GameSpawnRecipe;
use crate::tree::AssetTree;

/// The units of a plan a compile builds; it only checks the others against the last compile.
pub(crate) enum CompileSelection {
  Everything,
  Named {
    rules: HashSet<AssetRule>,
    /// Each by its directory, `levels/jupiter`.
    levels: HashSet<XrayLogicalPath>,
  },
}

impl CompileSelection {
  /// No unit, for a compile that only checks.
  pub(crate) fn nothing() -> Self {
    Self::Named {
      rules: HashSet::default(),
      levels: HashSet::default(),
    }
  }

  /// The units of `plan` that `targets` name, with the levels a named game spawn is built from: the edge from a spawn
  /// to its levels is its recipe's, which `source` holds.
  ///
  /// # Errors
  ///
  /// Returns an error naming a level the plan compiles no unit of: none the rawdata holds, or one refused whole.
  pub(crate) fn of(plan: &CompilePlan, source: &AssetTree, targets: &GamedataTargets) -> XrfResult<Self> {
    if targets.is_everything() {
      return Ok(Self::Everything);
    }

    let planned: HashSet<XrayLogicalPath> = plan
      .list()
      .filter_map(|planned| Self::find_level(&planned.unit))
      .collect();
    let mut levels: HashSet<XrayLogicalPath> = HashSet::default();

    for name in &targets.levels {
      match LevelPaths::get_level(name).filter(|level| planned.contains(level)) {
        Some(level) => levels.insert(level),
        None => {
          return Err(XrfError::not_found(format!(
            "the rawdata holds no level {name} that compiles; a refused one is named by a compile of everything"
          )));
        }
      };
    }

    if targets.rules.contains(&AssetRule::GameSpawn) {
      for spawn in &plan.spawns {
        // A recipe that does not read builds nothing: its spawn is refused, and needs no level.
        let Ok(recipe) = GameSpawnRecipe::get_path(&spawn.unit.asset)
          .and_then(|path| source.read_listed(&path))
          .and_then(GameSpawnRecipe::read_from_bytes)
        else {
          continue;
        };

        levels.extend(recipe.levels.iter().filter_map(|name| LevelPaths::get_level(name)));
      }
    }

    Ok(Self::Named {
      rules: targets.rules.iter().copied().collect(),
      levels,
    })
  }

  pub(crate) fn contains(&self, unit: &AssetUnit) -> bool {
    match self {
      Self::Everything => true,
      Self::Named { rules, levels } => {
        rules.contains(&unit.rule) || Self::find_level(unit).is_some_and(|level| levels.contains(&level))
      }
    }
  }

  /// The level `unit` is, or whose directory it stands in.
  fn find_level(unit: &AssetUnit) -> Option<XrayLogicalPath> {
    match unit.rule {
      AssetRule::Level => Some(unit.asset.clone()),
      _ => LevelPaths::find_of_gamedata(&unit.asset),
    }
  }
}
