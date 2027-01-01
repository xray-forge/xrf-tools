use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xrf_cache::DerivedDataCache;
use xrf_game_state::GameDefinitions;
use xrf_sound_definition::SoundDefinitions;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level_registry::GameLevelRegistry;

/// Data of the tree read once and kept for every game and level: its configs, definitions, materials and held levels.
pub struct GameHost {
  tree: GameFileSystem,
  configs: Arc<GameConfigs>,
  definitions: Arc<GameDefinitions>,
  sound_definitions: Arc<SoundDefinitions>,
  materials: Arc<GameMtlFile>,
  /// Cache of data derived from level files, such as built collision, kept between runs; `None` derives it anew each
  /// run.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// Opened levels still held, shared by a game, a level change and a preload.
  levels: GameLevelRegistry,
}

impl GameHost {
  /// Creates the host of `tree` with its `configs` and `materials` and no definitions.
  pub(crate) fn new(tree: GameFileSystem, configs: GameConfigs, materials: GameMtlFile) -> Self {
    Self {
      tree,
      configs: Arc::new(configs),
      definitions: Arc::default(),
      sound_definitions: Arc::default(),
      materials: Arc::new(materials),
      derived_data: None,
      levels: GameLevelRegistry::default(),
    }
  }

  /// Sets the tree's `definitions`.
  pub(crate) fn with_definitions(mut self, definitions: GameDefinitions) -> Self {
    self.definitions = Arc::new(definitions);
    self
  }

  /// Sets the tree's `definitions` of sounds.
  pub(crate) fn with_sound_definitions(mut self, definitions: SoundDefinitions) -> Self {
    self.sound_definitions = Arc::new(definitions);
    self
  }

  /// Sets the `cache` of data derived from level files.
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

  pub fn get_definitions(&self) -> &Arc<GameDefinitions> {
    &self.definitions
  }

  pub fn get_sound_definitions(&self) -> &Arc<SoundDefinitions> {
    &self.sound_definitions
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
