use std::path::Path;
use std::sync::Arc;

use xray_spawn::SpawnSectionClasses;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxResolution};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::XraySearch;

/// Configs that a game spawn is built with.
pub(crate) struct GameSpawnConfigs {
  /// Level list of the game.
  pub(crate) level_list: Arc<LtxResolution>,
  pub(crate) classes: SpawnSectionClasses,
}

impl GameSpawnConfigs {
  /// Path of the game's level list.
  pub(crate) const LEVEL_LIST: &'static str = "configs\\game_levels.ltx";

  const DIRECTORY: &'static str = "configs";
  const LEVEL_LIST_NAME: &'static str = "game_levels.ltx";

  /// Reads the configs of `search`. When they do not read whole, as in a tree that only changes a game, section classes
  /// come from the built-in table alone, as in `xray-spawn build`.
  ///
  /// # Errors
  ///
  /// Returns an error when the level list does not read.
  pub(crate) fn read(search: &XraySearch) -> XrfResult<Self> {
    let project: LtxProject = LtxProject::open_lean_at_search_opt(
      Path::new(Self::DIRECTORY),
      search,
      Some(Self::DIRECTORY),
      LtxProjectOptions::default(),
    )?;

    Ok(Self {
      level_list: project.read_resolution(&project.config_path(Self::LEVEL_LIST_NAME)?)?,
      classes: project
        .system_ltx()
        .map(|system| SpawnSectionClasses::from_configs(&system.ltx))
        .unwrap_or_default(),
    })
  }

  pub(crate) fn get_level_list(&self) -> &Ltx {
    &self.level_list.ltx
  }
}
