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
use crate::visual::game_lamps::GameLamps;
use crate::visual::game_released_objects::GameReleasedObjects;

/// Presentation's data that outlives each game and level: the audio server, the shader overrides, the item catalog and
/// the lamps of every level.
pub struct GamePresentationHost {
  audio: LevelAudio,
  shader_overrides: BTreeMap<String, String>,
  items: Arc<GameItemCatalog>,
  lamps: GameLamps,
}

impl GamePresentationHost {
  /// Reads the host from `tree`, its `configs` and its `definitions`, and starts the audio server.
  ///
  /// Shader overrides or a catalog that do not read are logged and left out.
  ///
  /// # Errors
  ///
  /// Returns an error when the audio server cannot start.
  pub(crate) fn read(tree: &GameFileSystem, configs: &GameConfigs, definitions: &GameDefinitions) -> XrfResult<Self> {
    // Without its overrides, the game draws with the embedded shaders.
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
      lamps: GameLamps::new(&definitions.placements, &GameReleasedObjects::read(configs)),
    })
  }

  /// Reads the tree's shader sources under `shaders\xrf`, by module name (`ShaderOverrides`).
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  fn read_shader_overrides(tree: &GameFileSystem) -> XrfResult<BTreeMap<String, String>> {
    ShaderOverrides::read(&tree.search()?, EmbeddedShaders::list_names())
  }

  /// Returns the tree's item catalog.
  pub fn get_items(&self) -> &Arc<GameItemCatalog> {
    &self.items
  }

  /// Returns the lamps of every level.
  pub(crate) fn get_lamps(&self) -> &GameLamps {
    &self.lamps
  }

  /// Returns the tree's shader overrides, by module name.
  pub(crate) fn get_shader_overrides(&self) -> &BTreeMap<String, String> {
    &self.shader_overrides
  }

  /// Returns the level audio; clones share one server.
  pub(crate) fn get_audio(&self) -> &LevelAudio {
    &self.audio
  }
}
