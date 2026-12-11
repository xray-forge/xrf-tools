use std::collections::BTreeMap;

use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XrayLogicalPath};

use crate::decompile::planned_level::PlannedLevel;
use crate::level::LevelPaths;

/// What a decompile of a gamedata is to do: its files told apart by whether one is converted alone or with its level's.
pub(crate) struct DecompilePlan<'a> {
  /// The files converted one at a time, in the order of their paths.
  pub(crate) files: Vec<&'a XrayAsset>,
  /// The directories holding a level's main file, in the order of their names.
  pub(crate) levels: Vec<PlannedLevel<'a>>,
  /// Every file of the two.
  assets: HashMap<&'a XrayLogicalPath, &'a XrayAsset>,
}

impl<'a> DecompilePlan<'a> {
  pub(crate) fn of(assets: Vec<&'a XrayAsset>) -> Self {
    let directories: HashSet<XrayLogicalPath> = assets
      .iter()
      .filter_map(|asset| LevelPaths::find_of_level_file(asset.get_logical_path()))
      .collect();
    let mut files: Vec<&XrayAsset> = Vec::with_capacity(assets.len());
    let mut levels: BTreeMap<XrayLogicalPath, Vec<&XrayAsset>> = BTreeMap::new();

    for asset in &assets {
      let path: &XrayLogicalPath = asset.get_logical_path();

      match LevelPaths::find_of_gamedata(path).filter(|level| directories.contains(level)) {
        Some(level) => levels.entry(level).or_default().push(asset),
        None => files.push(asset),
      }
    }

    Self {
      files,
      levels: levels
        .into_iter()
        .map(|(asset, files)| PlannedLevel { asset, files })
        .collect(),
      assets: assets
        .into_iter()
        .map(|asset| (asset.get_logical_path(), asset))
        .collect(),
    }
  }

  /// How many units the plan converts.
  pub(crate) fn count(&self) -> usize {
    self.files.len() + self.levels.len()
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
