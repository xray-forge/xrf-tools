use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_gamemtl::GameMtlFile;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;

/// Tree data the game reads once and keeps for every game and level: the mounted tree, its configs and game
/// materials, with where levels' built collision is kept. It outlives each game and level.
pub struct GameHost {
  tree: GameFileSystem,
  configs: Arc<GameConfigs>,
  materials: Arc<GameMtlFile>,
  /// Where levels' built collision is kept between runs; `None` builds each level anew.
  collision_cache: Option<Arc<dyn DerivedDataCache>>,
}

impl GameHost {
  /// Creates the host of `tree` with its `configs` and `materials`.
  pub(crate) fn new(tree: GameFileSystem, configs: GameConfigs, materials: GameMtlFile) -> Self {
    Self {
      tree,
      configs: Arc::new(configs),
      materials: Arc::new(materials),
      collision_cache: None,
    }
  }

  /// Keeps levels' built collision in `cache`, `None` for none.
  pub(crate) fn with_collision_cache(mut self, cache: Option<Arc<dyn DerivedDataCache>>) -> Self {
    self.collision_cache = cache;
    self
  }

  pub fn get_file_system(&self) -> &GameFileSystem {
    &self.tree
  }

  pub fn get_configs(&self) -> &Arc<GameConfigs> {
    &self.configs
  }

  pub(crate) fn get_materials(&self) -> &Arc<GameMtlFile> {
    &self.materials
  }

  pub(crate) fn get_collision_cache(&self) -> Option<&Arc<dyn DerivedDataCache>> {
    self.collision_cache.as_ref()
  }
}
