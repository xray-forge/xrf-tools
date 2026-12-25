use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_game_state::GameDefinitions;
use xrf_gamemtl::GameMtlFile;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level_registry::GameLevelRegistry;

/// Tree data the game reads once and keeps for every game and level: the mounted tree, its configs, definitions
/// and game materials, with where levels' built collision is kept and the levels still held. It outlives each game and
/// level.
pub struct GameHost {
  tree: GameFileSystem,
  configs: Arc<GameConfigs>,
  definitions: GameDefinitions,
  materials: Arc<GameMtlFile>,
  /// Where what levels derive from their files, their built collision among it, is kept between runs; `None` derives
  /// it anew each run.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// The levels opened that something still holds, which a game, a travel or a preload opening one shares.
  levels: GameLevelRegistry,
}

impl GameHost {
  /// Creates the host of `tree` with its `configs` and `materials`, defining nothing.
  pub(crate) fn new(tree: GameFileSystem, configs: GameConfigs, materials: GameMtlFile) -> Self {
    Self {
      tree,
      configs: Arc::new(configs),
      definitions: GameDefinitions::default(),
      materials: Arc::new(materials),
      derived_data: None,
      levels: GameLevelRegistry::default(),
    }
  }

  /// Starts games by `definitions`, the tree's own.
  pub(crate) fn with_definitions(mut self, definitions: GameDefinitions) -> Self {
    self.definitions = definitions;
    self
  }

  /// Keeps what levels derive from their files in `cache`, `None` for none.
  pub(crate) fn with_derived_data(mut self, cache: Option<Arc<dyn DerivedDataCache>>) -> Self {
    self.derived_data = cache;
    self
  }

  pub fn get_file_system(&self) -> &GameFileSystem {
    &self.tree
  }

  pub fn get_configs(&self) -> &Arc<GameConfigs> {
    &self.configs
  }

  pub(crate) fn get_definitions(&self) -> &GameDefinitions {
    &self.definitions
  }

  pub(crate) fn get_materials(&self) -> &Arc<GameMtlFile> {
    &self.materials
  }

  pub(crate) fn get_derived_data(&self) -> Option<&Arc<dyn DerivedDataCache>> {
    self.derived_data.as_ref()
  }

  pub(crate) fn get_levels(&self) -> &GameLevelRegistry {
    &self.levels
  }
}
