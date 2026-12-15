use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;
use std::thread;

use rayon::ThreadPool;
use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_game_state::{GameFileSystem, GameLevel, GameLevelEntry, GameLevelLoader, GameLevelState};
use xrf_level_presentation::LevelRenderSource;
use xrf_world::WorldLevelSource;

use crate::level::game_loading_picture::GameLoadingPicture;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_travel_level::GameTravelLevel;
use crate::load::game_travel_request::GameTravelRequest;
use crate::load::game_travelled::GameTravelled;

/// Level change reading on its own thread while the main thread draws the loading view and the loop holds: the level
/// for the world and, when the game enters it, its simulated part (`GameLevelLoader::read_state`), each on the pool at
/// once, the part entered with the visuals of the level read for the world. Dropped early, its thread finishes alone
/// and its result is discarded.
pub(crate) struct GameTravel {
  events: Receiver<GameTravelled>,
  /// Levels the one read comes after when the loop entered it already (a replay); `None` when the game enters it.
  entered: Option<u32>,
}

impl GameTravel {
  /// Starts reading the level `request` asks for on `pool`, reporting to `progress` and waking the main thread through
  /// `waker` for each message.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn start(
    request: GameTravelRequest,
    pool: Arc<ThreadPool>,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> XrfResult<Self> {
    let GameTravelRequest {
      levels,
      host,
      name,
      entered,
      seed,
    } = request;
    let is_entering: bool = entered.is_none();
    let (sender, events) = mpsc::channel::<GameTravelled>();

    thread::Builder::new()
      .name(String::from("xrf-game-travel"))
      .spawn(move || {
        let tell = |travelled: GameTravelled| {
          // A main thread that stopped waiting has let the change go.
          if sender.send(travelled).is_ok() {
            waker.wake_by_ref();
          }
        };
        let image: Option<OverlayImage> = levels
          .get_host()
          .get_file_system()
          .search()
          .ok()
          .and_then(|search| GameLoadingPicture::read(&search, &name, seed));

        if let Some(image) = image {
          tell(GameTravelled::Picture(image));
        }

        let level: XrfResult<GameTravelLevel> = Self::read(&levels, &host, name, is_entering, &pool, &progress);

        tell(GameTravelled::Level(Box::new(level)));
      })?;

    Ok(Self { events, entered })
  }

  /// Returns how many levels the one read comes after when the loop entered it already; `None` when the game enters it.
  pub(crate) fn get_entered(&self) -> Option<u32> {
    self.entered
  }

  /// Takes messages since the last take, in order; a thread that ended without a level reports a panic.
  pub(crate) fn take(&self) -> Vec<GameTravelled> {
    let mut travelled: Vec<GameTravelled> = Vec::new();

    loop {
      match self.events.try_recv() {
        Ok(event) => travelled.push(event),
        Err(TryRecvError::Empty) => return travelled,
        Err(TryRecvError::Disconnected) => {
          if !travelled.iter().any(|event| matches!(event, GameTravelled::Level(_))) {
            travelled.push(GameTravelled::Level(Box::new(Err(XrfError::internal(
              "reading the level panicked",
            )))));
          }

          return travelled;
        }
      }
    }
  }

  /// Reads level `name` for the world, heard through `host`'s audio, and its simulated part when `is_entering`, at
  /// once on `pool`; the part reads its visuals through the level read for the world, which draws them.
  fn read(
    levels: &GameLevelLoader,
    host: &GamePresentationHost,
    name: String,
    is_entering: bool,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<GameTravelLevel> {
    let tree: &GameFileSystem = levels.get_host().get_file_system();
    let (level, state): (XrfResult<GameLevel>, XrfResult<Option<GameLevelState>>) = pool.join(
      || {
        progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("travel level");
          GameLevel::open(tree, &name, pool)
        })
      },
      || {
        is_entering
          .then(|| progress.run(GameLoadStage::Physics, || levels.read_state(&name)))
          .transpose()
      },
    );
    let level: GameLevel = level?;
    // A simulated part that does not read ends the change before the world's source is built for nothing.
    let entry: Option<GameLevelEntry> = state?.map(|state| GameLevelEntry::new(state, &level, tree));
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("travel level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
    }));

    Ok(GameTravelLevel {
      name,
      source,
      environment: level.get_environment().cloned(),
      entry,
    })
  }
}
