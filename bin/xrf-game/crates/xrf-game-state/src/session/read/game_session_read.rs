use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_physics::PhysicsWorld;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_map::GameLevelMap;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_observer::GameSessionReadObserver;
use crate::session::read::game_session_read_stage::GameSessionReadStage;
use crate::session::read::game_session_recording::GameSessionRecording;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start::GameStart;

/// What the simulation read to open a session from a spawn's start, before the session is put together: the request,
/// the run's host, the replay and recording it asked for, the new game's start, and the level's physics and AI map.
/// `GameSession::open` takes it.
pub struct GameSessionRead {
  pub(crate) request: GameLoadRequest,
  pub(crate) host: Arc<GameHost>,
  pub(crate) recording: GameSessionRecording,
  pub(crate) start: GameStart,
  pub(crate) physics: PhysicsWorld,
  pub(crate) map: GameLevelMap,
}

impl GameSessionRead {
  /// Reads what `request` opens from `spawn` with the run's `host`: the replay and recording first, so one that does
  /// not read or write stops the read before any level file is read; then the new game's start beside the level's
  /// physics and AI map, on `context`'s pool, telling its observer of the start's and the physics' stages.
  ///
  /// # Errors
  ///
  /// Returns the recording's error, else the start's, the physics' or the map's, in that order.
  pub fn read(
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

    // Kept apart from the spawn, which the new game's read takes.
    let level_name: String = spawn.level.name.clone();
    let tree: &GameFileSystem = host.get_file_system();
    let configs: &GameConfigs = host.get_configs();
    // The new game and the level's physics and map read different files and share nothing until the state is put
    // together, so each reads on the pool at once. The physics, the longest, starts first, on this thread; the map and
    // the start are left for the pool's other workers.
    let ((physics, map), start): ((XrfResult<PhysicsWorld>, XrfResult<GameLevelMap>), XrfResult<GameStart>) = pool
      .install(|| {
        xrf_job::parallel::join(
          || {
            xrf_job::parallel::join(
              || {
                Self::run_stage(observer, GameSessionReadStage::Physics, || {
                  xrf_profiler::scope!("load physics");
                  GameLevelLoader::read_physics(tree, &level_name, host.get_materials())
                })
              },
              // Read well inside the collision's time, so it reports under no stage of its own.
              || {
                xrf_profiler::scope!("load navigation grid");
                GameLevelLoader::read_map(tree, &level_name)
              },
            )
          },
          || {
            Self::run_stage(observer, GameSessionReadStage::Start, || {
              xrf_profiler::scope!("load new game");
              Self::read_start(tree, configs, spawn, seed)
            })
          },
        )
      });
    let start: GameStart = start?;
    let physics: PhysicsWorld = physics?;
    let map: GameLevelMap = map?;

    Ok(Self {
      request: request.clone(),
      host,
      recording,
      start,
      physics,
      map,
    })
  }

  /// Reads the new game's start from `spawn` with `configs` on `tree`, every draw keyed by `seed`, and logs what its
  /// objects wear and trade.
  ///
  /// # Errors
  ///
  /// Returns the start's error.
  fn read_start(
    tree: &GameFileSystem,
    configs: &GameConfigs,
    spawn: GameSpawnStart,
    seed: u64,
  ) -> XrfResult<GameStart> {
    let start: GameStart = GameStart::read(tree, configs, spawn, seed)?;

    log::info!(
      "{} objects wear a visual, {} traders of {} specific characters",
      start.objects.get_visuals().len(),
      start.objects.get_traders().len(),
      start.objects.get_used_characters().len()
    );

    Ok(start)
  }

  /// Runs `work` as `stage`, telling `observer` it began and then that it finished, whatever `work` returns.
  fn run_stage<T>(observer: &dyn GameSessionReadObserver, stage: GameSessionReadStage, work: impl FnOnce() -> T) -> T {
    observer.begin(stage);

    let done: T = work();

    observer.finish(stage);

    done
  }
}
