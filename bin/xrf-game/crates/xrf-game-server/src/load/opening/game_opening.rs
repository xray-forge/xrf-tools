use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xray_gamemtl::GameMtlFile;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_state::{GameDefinitions, GameSpawn, GameSpawnStart};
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

/// Game opening on its own thread. It builds the run's host if there is none, reads the spawn, then opens the session,
/// with the parts `P` read beside each step. Dropped early, the thread finishes and its result is discarded.
pub(crate) struct GameOpening<P: GameLoadParts> {
  task: GameLoadTask<GameOpened<P>>,
}

/// Parts of a host read from the tree beside the spawn, before the host is created.
struct GameHostRead<P: GameLoadParts> {
  configs: GameConfigs,
  definitions: GameDefinitions,
  materials: GameMtlFile,
  parts: P::Host,
}

impl<P: GameLoadParts> GameOpening<P> {
  /// Starts opening `request` on `workers`. Stages are reported to `progress`, and each message wakes `waker`.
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

  /// Takes the messages since the last take, in order. A load that ended without a session adds a failure.
  pub(crate) fn take(&self) -> Vec<GameOpened<P>> {
    self.task.take(
      |opened| matches!(opened, GameOpened::Session(_)),
      || GameOpened::Session(Box::new(Err(XrfError::internal("opening the game panicked")))),
    )
  }

  /// Opens `request`, sending each result through `tell`, with the session last.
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

  /// Returns the start of the session: the run's host, the spawn, the parts' start and the build. Sends a host it built
  /// and the loading picture through `tell`.
  ///
  /// Building a host mounts the tree, then reads the configs, definitions, materials and the parts' host while the
  /// spawn reads.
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
    // The parts' start needs the spawn's objects before the simulation takes them.
    let start = |host: GameRunHost<P>, spawn: GameSpawn| -> XrfResult<GameOpeningStart<P>> {
      let spawn: GameSpawnStart = GameSpawnStart::of_spawn(&request.spawn, spawn, host.game.get_definitions())?;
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
      let spawn: GameSpawn = progress.run(GameLoadStage::Spawn, || {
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
        // Read first, so an invalid definition fails the load early.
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

    // Sent before the spawn is checked, so a spawn that does not read leaves the host for the next start.
    tell(GameOpened::Host(host.clone()));

    start(host, spawn?)
  }

  /// Reads spawn `name` from `tree`, logging how long it took.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn is missing or does not read.
  fn read_spawn(tree: &GameFileSystem, name: &str) -> XrfResult<GameSpawn> {
    let started: Instant = Instant::now();
    let spawn: GameSpawn = tree.read_spawn(name)?;

    log::info!("Spawn '{name}' read in {:.1?}", started.elapsed());

    Ok(spawn)
  }
}
