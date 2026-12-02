use std::sync::Arc;

use xrf_gamemtl::GameMtlFile;
use xrf_level_source::LevelAudio;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;

/// Tree data read once and kept for every game and level: the mounted tree, configs, game materials and the audio
/// server. It outlives each game and level, like the window and renderer (`GameApp`).
pub struct GameHost {
  tree: GameFileSystem,
  configs: Arc<GameConfigs>,
  materials: Arc<GameMtlFile>,
  audio: LevelAudio,
}

impl GameHost {
  /// Creates the host of `tree` with its `configs`, `materials` and `audio`.
  pub fn new(tree: GameFileSystem, configs: GameConfigs, materials: GameMtlFile, audio: LevelAudio) -> Self {
    Self {
      tree,
      configs: Arc::new(configs),
      materials: Arc::new(materials),
      audio,
    }
  }

  pub fn get_file_system(&self) -> &GameFileSystem {
    &self.tree
  }

  pub fn get_configs(&self) -> &Arc<GameConfigs> {
    &self.configs
  }

  pub fn get_materials(&self) -> &Arc<GameMtlFile> {
    &self.materials
  }

  /// Returns the level audio; clones share one server.
  pub fn get_audio(&self) -> &LevelAudio {
    &self.audio
  }
}
