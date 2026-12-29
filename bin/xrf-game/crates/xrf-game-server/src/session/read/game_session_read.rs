use std::sync::Arc;

use uuid::Uuid;
use xrf_error::XrfResult;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_state::{GameLevelMap, GameSpawnStart, GameStart, GameStartParts};

use crate::host::game_configs::GameConfigs;
use crate::host::game_host::GameHost;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_stage::GameSessionReadStage;
use crate::session::read::game_session_recording::GameSessionRecording;

/// Input of a session read before it opens. The level and its physics are not part of it.
pub(crate) struct GameSessionRead {
  pub(crate) request: GameLoadRequest,
  pub(crate) host: Arc<GameHost>,
  pub(crate) recording: GameSessionRecording,
  /// GUID of the spawn the game starts from.
  pub(crate) spawn_guid: Uuid,
  pub(crate) start: GameStart,
  pub(crate) map: GameLevelMap,
}

impl GameSessionRead {
  /// Reads the input of `request` from `spawn` with the run's `host`. The recording opens first, so an unusable one
  /// stops the read early; then the new game and the AI map read in parallel on `context`'s pool.
  ///
  /// # Errors
  ///
  /// Returns the first error of the recording, the new game's start and the AI map.
  pub(crate) fn read(
    request: &GameLoadRequest,
    host: Arc<GameHost>,
    spawn: GameSpawnStart,
    context: GameSessionReadContext<'_>,
  ) -> XrfResult<Self> {
    let GameSessionReadContext { pool, observer } = context;
    let recording: GameSessionRecording = GameSessionRecording::open(request, &spawn)?;
    let seed: u64 = request.game.get_seed();

    if let GameLoadSource::New { .. } = &request.game {
      log::info!("New game seed {seed}; start {} {seed} starts the same game", spawn.name);
    }

    // Copied, as the new game's read takes the spawn.
    let spawn_guid: Uuid = spawn.spawn.guid;
    let level_name: String = spawn.level.name.clone();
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
            Self::read_start(&host, spawn, seed, request.game.get_loadout().cloned())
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
      spawn_guid,
      start,
      map,
    })
  }

  /// Reads the new game's start from `spawn` on `host`, with random draws keyed by `seed` and the `loadout` chosen for
  /// the player.
  ///
  /// # Errors
  ///
  /// Returns an error when the start does not read.
  fn read_start(
    host: &GameHost,
    spawn: GameSpawnStart,
    seed: u64,
    loadout: Option<LoadoutChoice>,
  ) -> XrfResult<GameStart> {
    let configs: &GameConfigs = host.get_configs();
    let start: GameStart = GameStart::read(GameStartParts {
      spawn,
      configs,
      definitions: host.get_definitions(),
      characters: configs.read_characters(),
      engine: host.get_file_system().get_engine().engine,
      seed,
      loadout,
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
