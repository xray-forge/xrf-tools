use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_state::{GameLevelMap, GameStart, GameStartParts, GameWorldStart, NewGame, NewGameOptions};

use crate::host::game_configs::GameConfigs;
use crate::host::game_host::GameHost;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_stage::GameSessionReadStage;
use crate::session::read::game_session_recording::GameSessionRecording;

/// Input of a session read before it opens. The level and its physics are not part of it.
pub(crate) struct GameSessionRead {
  pub(crate) request: GameSessionRequest,
  pub(crate) host: Arc<GameHost>,
  pub(crate) recording: GameSessionRecording,
  pub(crate) start: GameStart,
  pub(crate) map: GameLevelMap,
}

impl GameSessionRead {
  /// Reads the input of `request` from `world` with the run's `host`. The recording opens first, so an unusable one
  /// stops the read early; then the new game and the AI map read in parallel on `context`'s pool.
  ///
  /// # Errors
  ///
  /// Returns the first error of the recording, the new game's start and the AI map.
  pub(crate) fn read(
    request: &GameSessionRequest,
    host: Arc<GameHost>,
    world: GameWorldStart,
    context: GameSessionReadContext<'_>,
  ) -> XrfResult<Self> {
    let GameSessionReadContext { pool, observer } = context;
    let recording: GameSessionRecording = GameSessionRecording::open(request, &world.graph)?;

    if request.saved.is_none() {
      log::info!("Starting {}", NewGameOptions::from(request.game.clone()));
    }

    // Copied, as the new game's read takes the world.
    let level_name: String = world.level.name.clone();
    // The new game and the AI map read different files, so both read on the pool in parallel. The map ends well before
    // the start, so it has no stage.
    let (map, start): (XrfResult<GameLevelMap>, XrfResult<GameStart>) = pool.install(|| {
      xrf_job::parallel::join(
        || {
          xrf_profiler::scope!("load navigation");
          GameLevelLoader::read_map(&host, &level_name)
        },
        || {
          GameSessionReadStage::Start.run(observer, || {
            xrf_profiler::scope!("load new game");
            Self::read_start(&host, world, request.game.clone())
          })
        },
      )
    });
    let start: GameStart = start?;
    let map: GameLevelMap = map?;

    Ok(Self {
      request: request.clone(),
      host,
      recording,
      start,
      map,
    })
  }

  /// Reads the start of the new `game` in `world` on `host`.
  ///
  /// # Errors
  ///
  /// Returns an error when the start does not read.
  fn read_start(host: &GameHost, world: GameWorldStart, game: NewGame) -> XrfResult<GameStart> {
    let configs: &GameConfigs = host.get_configs();
    let start: GameStart = GameStart::read(GameStartParts {
      world,
      configs,
      definitions: Arc::clone(host.get_definitions()),
      characters: configs.read_characters(),
      engine: host.get_file_system().get_engine().engine,
      seed: game.seed,
      loadout: game.loadout,
      facts: game.facts,
    })?;

    log::info!(
      "{} objects wear a visual, {} traders of {} specific characters",
      start.objects.get_visuals().len(),
      start.objects.get_traders().len(),
      start.objects.get_used_characters().len()
    );

    Ok(start)
  }
}
