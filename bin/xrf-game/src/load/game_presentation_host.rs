use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_level_source::LevelAudio;
use xrf_renderer::EmbeddedShaders;
use xrf_renderer_host::ShaderOverrides;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;

/// What presentation keeps for every game and level beside the game's own host: the audio server, the tree's shader
/// overrides and its item catalog. It outlives each game and level, like the window and renderer (`GameApp`).
pub(crate) struct GamePresentationHost {
  host: Arc<GameHost>,
  audio: LevelAudio,
  shader_overrides: BTreeMap<String, String>,
  items: Arc<GameItemCatalog>,
}

impl GamePresentationHost {
  /// Creates presentation's host over the game's `host` with the `audio` server, overriding no shader and listing no
  /// item.
  pub(crate) fn new(host: Arc<GameHost>, audio: LevelAudio) -> Self {
    Self {
      host,
      audio,
      shader_overrides: BTreeMap::new(),
      items: Arc::new(GameItemCatalog::default()),
    }
  }

  /// Reads the tree's shader sources under `shaders\xrf`, by module name (`ShaderOverrides`).
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file found cannot be read.
  pub(crate) fn read_shader_overrides(tree: &GameFileSystem) -> XrfResult<BTreeMap<String, String>> {
    ShaderOverrides::read(&tree.search()?, EmbeddedShaders::list_names())
  }

  /// The host listing `items` (`GameItemCatalog::read`).
  pub(crate) fn with_items(mut self, items: GameItemCatalog) -> Self {
    self.items = Arc::new(items);
    self
  }

  /// The host drawing with the tree's `shader_overrides` (`Self::read_shader_overrides`).
  pub(crate) fn with_shader_overrides(mut self, shader_overrides: BTreeMap<String, String>) -> Self {
    self.shader_overrides = shader_overrides;
    self
  }

  /// Returns the game's own host: the tree, configs and materials.
  pub(crate) fn get_host(&self) -> &Arc<GameHost> {
    &self.host
  }

  /// Returns the tree's item catalog, shared by every screen showing items.
  pub(crate) fn get_items(&self) -> &Arc<GameItemCatalog> {
    &self.items
  }

  /// Returns the tree's overrides of the renderer's shaders, by module name.
  pub(crate) fn get_shader_overrides(&self) -> &BTreeMap<String, String> {
    &self.shader_overrides
  }

  /// Returns the level audio; clones share one server.
  pub(crate) fn get_audio(&self) -> &LevelAudio {
    &self.audio
  }
}
