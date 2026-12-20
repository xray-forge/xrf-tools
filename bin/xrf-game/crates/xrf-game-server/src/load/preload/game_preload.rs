use std::sync::Arc;
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::ThreadPool;

use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_preloaded::GameServerPreloaded;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_thread::GameLoadThread;
use crate::session::game_level_loader::GameLevelLoader;

/// A level read on its own thread while the running game plays on, unheld: what the parts `P` show it by, read through
/// the level opened for the world, for a run showing the game to keep loaded beside the level played. Its simulated
/// part is not read, so no loop takes it. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GamePreload<P: GameLoadParts> {
  /// The level's name.
  name: String,
  reading: GameLoadThread<XrfResult<GameServerPreloaded<P>>>,
}

impl<P: GameLoadParts> GamePreload<P> {
  /// Starts reading level `name` of `levels`, shown through the parts' run `host`, on `pool`, waking the runner through
  /// `waker` once it is read.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn start(
    levels: GameLevelLoader,
    host: Arc<P::Host>,
    name: String,
    pool: Arc<ThreadPool>,
    waker: Waker,
  ) -> XrfResult<Self> {
    let read: String = name.clone();
    let reading: GameLoadThread<XrfResult<GameServerPreloaded<P>>> =
      GameLoadThread::spawn("xrf-game-preload", waker, move |tell| {
        tell(Self::read(&levels, &host, read, &pool));
      })?;

    Ok(Self { name, reading })
  }

  /// Returns the name of the level it reads.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Tells the level in `notices` once read. Returns `None` while it reads, else whether it was read or why not.
  pub(crate) fn advance(&self, notices: &mut Vec<GameServerNotice<P>>) -> Option<Result<(), String>> {
    let read: XrfResult<GameServerPreloaded<P>> = self
      .reading
      .take(|_| true, || Err(XrfError::internal("reading the level panicked")))
      .pop()?;

    Some(match read {
      Ok(preloaded) => {
        notices.push(GameServerNotice::Preloaded(Box::new(preloaded)));

        Ok(())
      }
      Err(error) => Err(error.to_string()),
    })
  }

  /// Reads level `name` for the world and what the parts show it by through their run `host`, on `pool`.
  fn read(
    levels: &GameLevelLoader,
    host: &P::Host,
    name: String,
    pool: &ThreadPool,
  ) -> XrfResult<GameServerPreloaded<P>> {
    let tree: &GameFileSystem = levels.get_host().get_file_system();
    let level: GameLevel = {
      xrf_profiler::scope!("preload level");
      GameLevel::open(levels.get_host(), &name, pool)?
    };

    Ok(GameServerPreloaded {
      level: P::read_level(host, tree, &level, pool),
      name,
    })
  }
}
