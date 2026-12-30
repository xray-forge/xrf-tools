use std::sync::Arc;
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::{GameDefinitions, GameWorldStart};
use xrf_job::parallel::ThreadPool;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_task::GameLoadTask;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_opening_start::GameOpeningStart;
use crate::load::opening::game_run_host::GameRunHost;
use crate::load::opening::game_world_files::GameWorldFiles;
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
  /// The world reads beside the materials and the parts of a host it builds.
  fn open_host(
    request: &GameOpeningRequest<P>,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
    tell: &dyn Fn(GameOpened<P>),
  ) -> XrfResult<GameOpeningStart<P>> {
    let GameOpeningRequest {
      load,
      host,
      build,
      derived_data,
    } = request;
    let read_world = |tree: &GameFileSystem, definitions: &GameDefinitions| -> XrfResult<GameWorldFiles> {
      progress.run(GameLoadStage::World, || {
        xrf_profiler::scope!("load world");
        pool.install(|| GameWorldFiles::read(tree, definitions))
      })
    };
    let (host, request, files): (GameRunHost<P>, GameSessionRequest, GameWorldFiles) = match host.clone() {
      Some(host) => {
        let definitions: &GameDefinitions = host.game.get_definitions();
        let request: GameSessionRequest = GameSessionRequest::resolve(load, definitions)?;
        let files: GameWorldFiles = read_world(host.game.get_file_system(), definitions)?;

        (host, request, files)
      }
      None => {
        let (host, files) = GameRunHost::open(&load.tree, derived_data.clone(), pool, progress, read_world)?;

        // Sent before the game is checked, so one that cannot start leaves the host for the next start.
        tell(GameOpened::Host(host.clone()));

        let request: GameSessionRequest = GameSessionRequest::resolve(load, host.game.get_definitions())?;

        (host, request, files?)
      }
    };
    let definitions: &GameDefinitions = host.game.get_definitions();
    let configs: &GameConfigs = host.game.get_configs();
    let mut world: GameWorldStart = GameWorldStart::place(
      files.graph,
      files.contents,
      definitions,
      configs,
      request.level.as_deref(),
    )?;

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
      || P::read_start(&host.game),
    );

    if let Some(image) = image {
      tell(GameOpened::Picture(image));
    }

    Ok(GameOpeningStart {
      request,
      start: start?,
      host,
      world,
      build: build.clone(),
    })
  }
}
