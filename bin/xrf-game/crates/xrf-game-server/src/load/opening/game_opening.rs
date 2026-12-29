use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_graph::WorldGraph;
use xrf_game_state::{GameDefinitions, GameWorldStart};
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
use crate::session::game_session_request::GameSessionRequest;

/// Game opening on its own thread. It builds the run's host if there is none, reads the world, then opens the session,
/// with the parts `P` read beside each step. Dropped early, the thread finishes and its result is discarded.
pub(crate) struct GameOpening<P: GameLoadParts> {
  task: GameLoadTask<GameOpened<P>>,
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
      .and_then(|start: GameOpeningStart<P>| GameOpenedSession::open(start, pool, progress));

    tell(GameOpened::Session(Box::new(session)));
  }

  /// Returns the start of the session: the run's host, the world, the parts' start and the build. Sends a host it built
  /// and the loading picture through `tell`.
  ///
  /// Building a host mounts the tree and reads the configs and definitions, which settle the game to open. The
  /// materials, the parts' host and the world then read in parallel.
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
    // The parts' start needs the placed objects before the simulation takes them.
    let start = |host: GameRunHost<P>, request: GameSessionRequest, graph: WorldGraph| {
      let definitions: &GameDefinitions = host.game.get_definitions();
      let configs: &GameConfigs = host.game.get_configs();
      let mut world: GameWorldStart = GameWorldStart::place(graph, definitions, configs)?;

      if let Some(actor) = &request.game.actor {
        world.set_actor(actor, definitions, configs)?;
      }

      let (image, start): (Option<P::Picture>, XrfResult<P::Start>) = pool.join(
        || {
          P::read_picture(
            host.game.get_file_system(),
            &world.level.name,
            request.get_picture_seed(),
          )
        },
        || P::read_start(&host.game, &world),
      );

      if let Some(image) = image {
        tell(GameOpened::Picture(image));
      }

      XrfResult::Ok(GameOpeningStart {
        request,
        start: start?,
        host,
        world,
        build: build.clone(),
      })
    };

    if let Some(host) = host.clone() {
      let request: GameSessionRequest = GameSessionRequest::resolve(request, &host.game.get_definitions().new_games)?;
      let graph: WorldGraph = progress.run(GameLoadStage::World, || {
        Self::read_world(host.game.get_file_system(), host.game.get_definitions())
      })?;

      return start(host, request, graph);
    }

    let tree: GameFileSystem = progress.run(GameLoadStage::Tree, || {
      pool.install(|| GameFileSystem::mount(&request.tree))
    })?;
    // Read first, so an invalid definition fails the load early.
    let configs: GameConfigs = tree.open_configs()?;
    let definitions: GameDefinitions =
      GameDefinitionFiles::read(&tree, Some(configs.get_system()))?.into_definitions()?;
    let request: XrfResult<GameSessionRequest> = GameSessionRequest::resolve(request, &definitions.new_games);
    let ((materials, parts), graph) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        pool.join(|| tree.read_materials(), || P::read_host(&tree, &configs, &definitions))
      },
      || {
        progress.run(GameLoadStage::World, || {
          xrf_profiler::scope!("load world");
          Self::read_world(&tree, &definitions)
        })
      },
    );
    let host: GameRunHost<P> = GameRunHost {
      parts: Arc::new(parts?),
      game: Arc::new(
        GameHost::new(tree, configs, materials?)
          .with_definitions(definitions)
          .with_derived_data(derived_data.clone()),
      ),
    };

    // Sent before the game is checked, so one that cannot start leaves the host for the next start.
    tell(GameOpened::Host(host.clone()));

    start(host, request?, graph?)
  }

  /// Reads the graph of the world that `definitions` make of the levels of `tree`, logging how long it took.
  ///
  /// # Errors
  ///
  /// Returns an error when a level's graph is missing or does not read, or the graphs do not join.
  fn read_world(tree: &GameFileSystem, definitions: &GameDefinitions) -> XrfResult<WorldGraph> {
    let started: Instant = Instant::now();
    let graph: WorldGraph = tree.read_world_graph(&definitions.levels)?;

    log::info!(
      "World of {} levels read in {:.1?}",
      graph.get_levels().len(),
      started.elapsed()
    );

    Ok(graph)
  }
}
