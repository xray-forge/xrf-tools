use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_server::{GameConfigs, GameFileSystem};
use xrf_game_state::GameDefinitions;
use xrf_level_presentation::LevelAudio;
use xrf_renderer::EmbeddedShaders;
use xrf_renderer_host::ShaderOverrides;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::sound::game_sound::GameSound;

/// What presentation keeps for every game and level beside the game's own host: the audio server, the tree's shader
/// overrides and its item catalog. It outlives each game and level, like the window and renderer (`GameApp`).
pub struct GamePresentationHost {
  audio: LevelAudio,
  shader_overrides: BTreeMap<String, String>,
  items: Arc<GameItemCatalog>,
}

impl GamePresentationHost {
  /// Reads presentation's host from `tree`, its `configs` and its `definitions`: the shader overrides and the item
  /// catalog, each left out with a warning when it does not read, then the audio server started.
  ///
  /// # Errors
  ///
  /// Returns an error when the audio server cannot start.
  pub(crate) fn read(tree: &GameFileSystem, configs: &GameConfigs, definitions: &GameDefinitions) -> XrfResult<Self> {
    // Overrides that do not read leave the game drawing with the embedded shaders.
    let shader_overrides: BTreeMap<String, String> = Self::read_shader_overrides(tree).unwrap_or_else(|error| {
      log::warn!("The shader overrides did not read, so the embedded shaders draw: {error}");
      BTreeMap::new()
    });
    let catalog: GameItemCatalog = {
      xrf_profiler::scope!("load item catalog");
      tree
        .search()
        .map(|search| GameItemCatalog::read(configs, definitions, &search))
        .unwrap_or_else(|error| {
          log::warn!("The tree's items cannot be listed, so screens show none: {error}");
          GameItemCatalog::default()
        })
    };
    let audio: LevelAudio = {
      xrf_profiler::scope!("load audio");
      GameSound::start()?
    };

    Ok(Self {
      audio,
      shader_overrides,
      items: Arc::new(catalog),
    })
  }

  /// Reads the tree's shader sources under `shaders\xrf`, by module name (`ShaderOverrides`).
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file found cannot be read.
  fn read_shader_overrides(tree: &GameFileSystem) -> XrfResult<BTreeMap<String, String>> {
    ShaderOverrides::read(&tree.search()?, EmbeddedShaders::list_names())
  }

  /// Returns the tree's item catalog, shared by every screen showing items.
  pub fn get_items(&self) -> &Arc<GameItemCatalog> {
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
