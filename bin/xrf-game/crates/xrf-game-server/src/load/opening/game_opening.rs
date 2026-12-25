use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_state::{GameDefinitions, GameSpawnStart};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_task::GameLoadTask;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_opening_start::GameOpeningStart;
use crate::load::opening::game_run_host::GameRunHost;

/// Game opening on its own thread while its runner goes on: builds the run's host unless one is handed over (sending
/// it at once), reads the spawn and the actor's level, sends the level's picture, then opens the session with pool
/// reads, the parts `P` reads beside each step. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GameOpening<P: GameLoadParts> {
  task: GameLoadTask<GameOpened<P>>,
}

/// What building a host reads from its tree beside the spawn: its configs, its definitions, its materials and the
/// parts' host, joined with the tree once the spawn's read lets it go.
struct GameHostRead<P: GameLoadParts> {
  configs: GameConfigs,
  definitions: GameDefinitions,
  materials: GameMtlFile,
  parts: P::Host,
}

impl<P: GameLoadParts> GameOpening<P> {
  /// Starts opening `request` as a load of `workers` with its host, or a host built from its tree when it has none,
  /// reporting to `progress` and waking the runner through `waker` for each message.
  pub(crate) fn start(
    request: GameOpeningRequest<P>,
    workers: &LoadWorkers,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> Self {
    let reader: LoadWorkers = workers.clone();
    let task: GameLoadTask<GameOpened<P>> = GameLoadTask::submit(
      workers,
      LoadPriority::Critical,
      waker,
      move |tell: &dyn Fn(GameOpened<P>)| {
        Self::open(&request, reader.get_pool(), &progress, tell);
      },
    );

    Self { task }
  }

  /// Takes messages since the last take, in order; a load that ended without a session reports a failure.
  pub(crate) fn take(&self) -> Vec<GameOpened<P>> {
    self.task.take(
      |opened| matches!(opened, GameOpened::Session(_)),
      || GameOpened::Session(Box::new(Err(XrfError::internal("opening the game panicked")))),
    )
  }

  /// Opens `request` with its host, sending each result through `tell`, the session last.
  fn open(
    request: &GameOpeningRequest<P>,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
    tell: &dyn Fn(GameOpened<P>),
  ) {
    let session: XrfResult<GameOpenedSession<P>> = Self::open_host(request, pool, progress, tell)
      .and_then(|start: GameOpeningStart<P>| GameOpenedSession::open(&request.load, start, pool, progress));

    tell(GameOpened::Session(Box::new(session)));
  }

  /// Returns the run's host, the request's or one built from its tree and sent through `tell`, with its spawn read,
  /// then the level's loading picture, sent through `tell`, read beside the parts' start, and the request's build.
  /// Building a host mounts the tree, then opens its configs, then reads its materials beside the parts' host, all
  /// while the spawn reads.
  fn open_host(
    request: &GameOpeningRequest<P>,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
    tell: &dyn Fn(GameOpened<P>),
  ) -> XrfResult<GameOpeningStart<P>> {
    let GameOpeningRequest {
      load: request,
      host,
      build,
      derived_data,
    } = request;
    // The parts' start reads the spawn as it placed its objects, before the simulation's read takes them.
    let start = |host: GameRunHost<P>, spawn: GameSpawnStart| -> XrfResult<GameOpeningStart<P>> {
      let seed: u64 = request.game.get_picture_seed();
      let (image, start): (Option<P::Picture>, XrfResult<P::Start>) = pool.join(
        || P::read_picture(host.game.get_file_system(), &spawn.level.name, seed),
        || P::read_start(&host.game, &spawn),
      );

      if let Some(image) = image {
        tell(GameOpened::Picture(image));
      }

      Ok(GameOpeningStart {
        start: start?,
        host,
        spawn,
        build: build.clone(),
      })
    };

    if let Some(host) = host.clone() {
      let spawn: GameSpawnStart = progress.run(GameLoadStage::Spawn, || {
        Self::read_spawn(host.game.get_file_system(), &request.spawn)
      })?;

      return start(host, spawn);
    }

    let tree: GameFileSystem = progress.run(GameLoadStage::Tree, || {
      pool.install(|| GameFileSystem::mount(&request.tree))
    })?;

    let (host_read, spawn) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        let configs: GameConfigs = tree.open_configs()?;
        // Before the rest, so a definition a game cannot take refuses it soon.
        let definitions: GameDefinitions =
          GameDefinitionFiles::read(&tree, Some(configs.get_system()))?.into_definitions()?;
        let (materials, parts) = pool.join(|| tree.read_materials(), || P::read_host(&tree, &configs, &definitions));

        XrfResult::Ok(GameHostRead::<P> {
          configs,
          definitions,
          materials: materials?,
          parts: parts?,
        })
      },
      || {
        progress.run(GameLoadStage::Spawn, || {
          xrf_profiler::scope!("load spawn");
          Self::read_spawn(&tree, &request.spawn)
        })
      },
    );
    let GameHostRead {
      configs,
      definitions,
      materials,
      parts,
    } = host_read?;
    let host: GameRunHost<P> = GameRunHost {
      game: Arc::new(
        GameHost::new(tree, configs, materials)
          .with_definitions(definitions)
          .with_derived_data(derived_data.clone()),
      ),
      parts: Arc::new(parts),
    };

    // Kept by the server before the spawn is looked at, so a spawn that does not read leaves the host for the next
    // start.
    tell(GameOpened::Host(host.clone()));

    start(host, spawn?)
  }

  /// Reads spawn `name` from `tree` as a new game places it, the time its line logs covering the file's read.
  ///
  /// # Errors
  ///
  /// Returns an error for a spawn that is missing or does not read, or that gives no start
  /// (`GameSpawnStart::of_spawn`).
  fn read_spawn(tree: &GameFileSystem, name: &str) -> XrfResult<GameSpawnStart> {
    let started: Instant = Instant::now();

    GameSpawnStart::of_spawn(name, tree.read_spawn(name)?, started)
  }
}
