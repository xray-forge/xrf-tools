use xrf_collections::{BTreeMap, HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XrayLogicalPath};

use crate::decompile::planned_level::PlannedLevel;
use crate::level::LevelPaths;
use crate::rule::{AssetPattern, AssetRule};
use crate::spawn::GameSpawnConfigs;

/// Files of a gamedata to decompile, split into those converted alone, those of levels, and game spawns.
pub(crate) struct DecompilePlan<'a> {
  /// Files converted one at a time, ordered by path.
  pub(crate) files: Vec<&'a XrayAsset>,
  /// Directories with a level's main file, ordered by name.
  pub(crate) levels: Vec<PlannedLevel<'a>>,
  /// Files under `spawns` that may be game spawns; empty for a gamedata without `configs\game_levels.ltx`.
  pub(crate) spawns: Vec<&'a XrayAsset>,
  /// Files kept as they are, whatever their rule.
  kept: &'a [AssetPattern],
  /// Every file of the three lists.
  assets: HashMap<&'a XrayLogicalPath, &'a XrayAsset>,
}

impl<'a> DecompilePlan<'a> {
  const SPAWNS_ROOT: &'static str = "spawns\\";

  /// Creates the plan for `assets`. Files that `kept` names stay as they are, and a level is named by its directory,
  /// since its files are converted together.
  pub(crate) fn of(assets: Vec<&'a XrayAsset>, kept: &'a [AssetPattern]) -> Self {
    let directories: HashSet<XrayLogicalPath> = assets
      .iter()
      .filter_map(|asset| LevelPaths::find_of_level_file(asset.get_logical_path()))
      .filter(|level| !Self::is_named(kept, level))
      .collect();
    let is_listing_levels: bool = assets
      .iter()
      .any(|asset| asset.get_logical_path().as_str() == GameSpawnConfigs::LEVEL_LIST);
    let mut files: Vec<&XrayAsset> = Vec::with_capacity(assets.len());
    let mut spawns: Vec<&XrayAsset> = Vec::new();
    let mut levels: BTreeMap<XrayLogicalPath, Vec<&XrayAsset>> = BTreeMap::new();

    for asset in &assets {
      let path: &XrayLogicalPath = asset.get_logical_path();

      match LevelPaths::find_of_gamedata(path).filter(|level| directories.contains(level)) {
        Some(level) => levels.entry(level).or_default().push(asset),
        None
          if is_listing_levels
            && path.as_str().starts_with(Self::SPAWNS_ROOT)
            && AssetRule::of_asset(path) == AssetRule::Spawn
            && !Self::is_named(kept, path) =>
        {
          spawns.push(asset);
        }
        None => files.push(asset),
      }
    }

    Self {
      files,
      levels: levels
        .into_iter()
        .map(|(asset, files)| PlannedLevel { asset, files })
        .collect(),
      spawns,
      kept,
      assets: assets
        .into_iter()
        .map(|asset| (asset.get_logical_path(), asset))
        .collect(),
    }
  }

  /// Returns whether the file at `path` is kept as it is, whatever its rule.
  pub(crate) fn keeps(&self, path: &XrayLogicalPath) -> bool {
    Self::is_named(self.kept, path)
  }

  fn is_named(patterns: &[AssetPattern], path: &XrayLogicalPath) -> bool {
    patterns.iter().any(|pattern| pattern.matches(path))
  }

  /// Returns the number of units to convert.
  pub(crate) fn count(&self) -> usize {
    self.files.len() + self.levels.len() + self.spawns.len()
  }

  /// Finds the gamedata file at `path`, unless it is excluded.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid engine path.
  pub(crate) fn find(&self, path: &str) -> XrfResult<Option<&'a XrayAsset>> {
    Ok(self.assets.get(&XrayLogicalPath::new(path)?).copied())
  }

  /// Returns whether the plan converts `asset`, a file or a level's directory.
  pub(crate) fn gives(&self, asset: &XrayLogicalPath) -> bool {
    self.assets.contains_key(asset) || self.levels.iter().any(|level| level.asset == *asset)
  }
}
