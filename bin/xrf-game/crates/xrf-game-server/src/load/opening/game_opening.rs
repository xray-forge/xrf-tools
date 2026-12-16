use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;
use std::thread;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::{GameConfigs, GameFileSystem, GameHost, GameSpawnStart};
use xrf_job::parallel::ThreadPool;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_opening_start::GameOpeningStart;
use crate::load::opening::game_run_host::GameRunHost;

/// Game opening on its own thread while its runner goes on: builds the run's host unless one is handed over (sending
/// it at once), reads the spawn and the actor's level, sends the level's picture, then opens the session with pool
/// reads, the parts `P` reads beside each step. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GameOpening<P: GameLoadParts> {
  events: Receiver<GameOpened<P>>,
}

impl<P: GameLoadParts> GameOpening<P> {
  /// Starts opening `request` on `pool` with its host, or a host built from its tree when it has none, reporting to
  /// `progress` and waking the runner through `waker` for each message.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn start(
    request: GameOpeningRequest<P>,
    pool: Arc<ThreadPool>,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> XrfResult<Self> {
    let (sender, events) = mpsc::channel::<GameOpened<P>>();

    thread::Builder::new()
      .name(String::from("xrf-game-open"))
      .spawn(move || {
        let tell = |opened: GameOpened<P>| {
          // A runner that stopped waiting has let the load go.
          if sender.send(opened).is_ok() {
            waker.wake_by_ref();
          }
        };

        Self::open(&request, &pool, &progress, &tell);
      })?;

    Ok(Self { events })
  }

  /// Takes messages since the last take, in order; a thread that ended without a session reports a panic.
  pub(crate) fn take(&self) -> Vec<GameOpened<P>> {
    let mut opened: Vec<GameOpened<P>> = Vec::new();

    loop {
      match self.events.try_recv() {
        Ok(event) => opened.push(event),
        Err(TryRecvError::Empty) => return opened,
        Err(TryRecvError::Disconnected) => {
          let is_answered: bool = opened.iter().any(|event| matches!(event, GameOpened::Session(_)));

          if !is_answered {
            opened.push(GameOpened::Session(Box::new(Err(XrfError::internal(
              "opening the game panicked",
            )))));
          }

          return opened;
        }
      }
    }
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
        GameSpawnStart::read(host.game.get_file_system(), &request.spawn)
      })?;

      return start(host, spawn);
    }

    let tree: GameFileSystem = progress.run(GameLoadStage::Tree, || GameFileSystem::mount(&request.tree))?;

    let (host_parts, spawn) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        let configs: GameConfigs = tree.open_configs()?;
        let (materials, parts) = pool.join(|| tree.read_materials(), || P::read_host(&tree, &configs));

        XrfResult::Ok((configs, materials?, parts?))
      },
      || {
        progress.run(GameLoadStage::Spawn, || {
          xrf_profiler::scope!("load spawn");
          GameSpawnStart::read(&tree, &request.spawn)
        })
      },
    );
    let (configs, materials, parts) = host_parts?;
    let host: GameRunHost<P> = GameRunHost {
      game: Arc::new(GameHost::new(tree, configs, materials)),
      parts: Arc::new(parts),
    };

    // Kept by the server before the spawn is looked at, so a spawn that does not read leaves the host for the next
    // start.
    tell(GameOpened::Host(host.clone()));

    start(host, spawn?)
  }
}
