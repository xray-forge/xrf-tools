use std::collections::BTreeMap;

use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XrayLogicalPath};

use crate::decompile::planned_level::PlannedLevel;
use crate::level::LevelPaths;
use crate::rule::{AssetPattern, AssetRule};
use crate::spawn::GameSpawnConfigs;

/// What a decompile of a gamedata is to do: its files told apart by whether one is converted alone, with its level's,
/// or from the levels.
pub(crate) struct DecompilePlan<'a> {
  /// The files converted one at a time, in the order of their paths.
  pub(crate) files: Vec<&'a XrayAsset>,
  /// The directories holding a level's main file, in the order of their names.
  pub(crate) levels: Vec<PlannedLevel<'a>>,
  /// The spawns that may be the game's own, built from its levels: those beside the list of them.
  pub(crate) spawns: Vec<&'a XrayAsset>,
  /// What is held as it is, whatever its rule.
  kept: &'a [AssetPattern],
  /// Every file of the three.
  assets: HashMap<&'a XrayLogicalPath, &'a XrayAsset>,
}

impl<'a> DecompilePlan<'a> {
  const SPAWNS_ROOT: &'static str = "spawns\\";

  /// The plan for `assets`, those `kept` names held as they are: a level by its directory, as its files are converted
  /// together.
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

  /// Whether the file at `path` is held as it is, whatever its rule.
  pub(crate) fn keeps(&self, path: &XrayLogicalPath) -> bool {
    Self::is_named(self.kept, path)
  }

  fn is_named(patterns: &[AssetPattern], path: &XrayLogicalPath) -> bool {
    patterns.iter().any(|pattern| pattern.matches(path))
  }

  /// How many units the plan converts.
  pub(crate) fn count(&self) -> usize {
    self.files.len() + self.levels.len() + self.spawns.len()
  }

  /// The file the gamedata gives at `path`, where it is not left out.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is none the engine could name.
  pub(crate) fn find(&self, path: &str) -> XrfResult<Option<&'a XrayAsset>> {
    Ok(self.assets.get(&XrayLogicalPath::new(path)?).copied())
  }

  /// Whether the plan converts `asset`, a file or a level's directory.
  pub(crate) fn gives(&self, asset: &XrayLogicalPath) -> bool {
    self.assets.contains_key(asset) || self.levels.iter().any(|level| level.asset == *asset)
  }
}
