use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_game_server::{GameConfigs, GameFileSystem, GameHost, GameLevel, GameLoadParts};
use xrf_game_state::{GameDefinitions, GameSpawnStart};
use xrf_job::parallel::ThreadPool;
use xrf_level_presentation::LevelRenderSource;

use crate::level::game_loading_picture::GameLoadingPicture;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_start::GamePresentationStart;

/// Parts the windowed game reads beside each load: its host, the loading picture, a new game's start and the level's
/// drawn source.
pub struct GamePresentationLoad;

impl GameLoadParts for GamePresentationLoad {
  const HAS_VIEW: bool = true;

  type Host = GamePresentationHost;
  type Picture = OverlayImage;
  type Start = GamePresentationStart;
  type Level = LevelRenderSource;

  fn read_host(tree: &GameFileSystem, configs: &GameConfigs, definitions: &GameDefinitions) -> XrfResult<Self::Host> {
    GamePresentationHost::read(tree, configs, definitions)
  }

  fn read_picture(tree: &GameFileSystem, level: &str, seed: u64) -> Option<Self::Picture> {
    tree
      .search()
      .ok()
      .and_then(|search| GameLoadingPicture::read(&search, level, seed))
  }

  fn read_start(game: &GameHost, spawn: &GameSpawnStart) -> XrfResult<Self::Start> {
    GamePresentationStart::read(game, spawn)
  }

  /// Reads the level's drawn source, lit by the lamps that the definitions place. It shares its visuals with the
  /// session's bodies and shells.
  fn read_level(host: &Self::Host, tree: &GameFileSystem, level: &GameLevel, pool: &ThreadPool) -> Self::Level {
    pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
      .without_ai_map()
      .with_lamps(
        host
          .get_lamps()
          .get(&level.get_snapshot().source.get_name().unwrap_or_default()),
      )
    })
  }
}
