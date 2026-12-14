use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;
use std::thread;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_game_state::{GameConfigs, GameFileSystem, GameHost, GameLoadRequest, GameSpawnStart};
use xrf_level_presentation::LevelAudio;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::level::game_loading_picture::GameLoadingPicture;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_opened::GameOpened;
use crate::load::game_opened_session::GameOpenedSession;
use crate::load::game_opening_start::GameOpeningStart;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_start::GamePresentationStart;
use crate::sound::game_sound::GameSound;

/// Game opening on its own thread while the main thread draws the loading view: builds the run's host unless one is
/// handed over (sending it at once), reads the spawn and the actor's level, sends the level's picture, then opens the
/// session with pool reads. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GameOpening {
  events: Receiver<GameOpened>,
}

impl GameOpening {
  /// Starts opening `request` on `pool` with the run's `host`, or a host built from the request's tree when `None`,
  /// reporting to `progress` and waking the main thread through `waker` for each message.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn start(
    request: GameLoadRequest,
    host: Option<Arc<GamePresentationHost>>,
    pool: Arc<ThreadPool>,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> XrfResult<Self> {
    let (sender, events) = mpsc::channel::<GameOpened>();

    thread::Builder::new()
      .name(String::from("xrf-game-open"))
      .spawn(move || {
        let tell = |opened: GameOpened| {
          // A main thread that stopped waiting has let the load go.
          if sender.send(opened).is_ok() {
            waker.wake_by_ref();
          }
        };

        Self::open(&request, host, &pool, &progress, &tell);
      })?;

    Ok(Self { events })
  }

  /// Takes messages since the last take, in order; a thread that ended without a session reports a panic.
  pub(crate) fn take(&self) -> Vec<GameOpened> {
    let mut opened: Vec<GameOpened> = Vec::new();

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

  /// Opens `request` with `host`, sending each result through `tell`, the session last.
  fn open(
    request: &GameLoadRequest,
    host: Option<Arc<GamePresentationHost>>,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
    tell: &dyn Fn(GameOpened),
  ) {
    let session: XrfResult<GameOpenedSession> = Self::open_host(request, host, pool, progress, tell)
      .and_then(|start: GameOpeningStart| GameOpenedSession::open(request, start, pool, progress));

    tell(GameOpened::Session(Box::new(session)));
  }

  /// Returns the run's host, `host` or one built from the request's tree and sent through `tell`, with the request's
  /// spawn read, then the level's loading picture, sent through `tell`, read beside presentation's start. Building a
  /// host mounts the tree, then opens its configs and materials while the spawn reads.
  fn open_host(
    request: &GameLoadRequest,
    host: Option<Arc<GamePresentationHost>>,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
    tell: &dyn Fn(GameOpened),
  ) -> XrfResult<GameOpeningStart> {
    // Presentation's start reads the spawn as it placed its objects, before the simulation's read takes them.
    let start = |host: Arc<GamePresentationHost>, spawn: GameSpawnStart| -> XrfResult<GameOpeningStart> {
      let seed: u64 = request.game.get_picture_seed();
      let (image, presentation): (Option<OverlayImage>, XrfResult<GamePresentationStart>) = pool.join(
        || {
          host
            .get_host()
            .get_file_system()
            .search()
            .ok()
            .and_then(|search| GameLoadingPicture::read(&search, &spawn.level.name, seed))
        },
        || GamePresentationStart::read(host.get_host().get_configs(), &spawn),
      );

      if let Some(image) = image {
        tell(GameOpened::Picture(image));
      }

      Ok(GameOpeningStart {
        presentation: presentation?,
        host,
        spawn,
      })
    };

    if let Some(host) = host {
      let spawn: GameSpawnStart = progress.run(GameLoadStage::Spawn, || {
        GameSpawnStart::read(host.get_host().get_file_system(), &request.spawn)
      })?;

      return start(host, spawn);
    }

    let tree: GameFileSystem = progress.run(GameLoadStage::Tree, || {
      xrf_profiler::scope!("load tree");
      GameFileSystem::mount(&request.tree)
    })?;

    log::info!(
      "Game tree {} mounted, engine {:?}",
      request.tree.display(),
      tree.get_engine().engine
    );

    let (host_parts, spawn) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        let opened: Instant = Instant::now();
        let configs: GameConfigs = tree.open_configs()?;

        log::info!("Configs opened, system.ltx resolved, in {:.1?}", opened.elapsed());

        // Overrides that do not read leave the game drawing with the embedded shaders.
        let shaders: BTreeMap<String, String> =
          GamePresentationHost::read_shader_overrides(&tree).unwrap_or_else(|error| {
            log::warn!("The shader overrides did not read, so the embedded shaders draw: {error}");
            BTreeMap::new()
          });

        // The item catalog reads the configs and string tables while the materials read.
        let (materials, items) = pool.join(
          || tree.read_materials(),
          || {
            xrf_profiler::scope!("load item catalog");
            tree
              .search()
              .map(|search| GameItemCatalog::read(&configs, &search))
              .unwrap_or_else(|error| {
                log::warn!("The tree's items cannot be listed, so screens show none: {error}");
                GameItemCatalog::default()
              })
          },
        );

        XrfResult::Ok((configs, materials?, items, shaders))
      },
      || {
        progress.run(GameLoadStage::Spawn, || {
          xrf_profiler::scope!("load spawn");
          GameSpawnStart::read(&tree, &request.spawn)
        })
      },
    );
    let (configs, materials, items, shaders) = host_parts?;
    let audio: LevelAudio = {
      xrf_profiler::scope!("load audio");
      GameSound::start()?
    };
    let host: Arc<GamePresentationHost> = Arc::new(
      GamePresentationHost::new(Arc::new(GameHost::new(tree, configs, materials)), audio)
        .with_shader_overrides(shaders)
        .with_items(items),
    );

    // Kept by the flow before the spawn is looked at, so a spawn that does not read leaves the host for the next start.
    tell(GameOpened::Host(Arc::clone(&host)));

    start(host, spawn?)
  }
}
