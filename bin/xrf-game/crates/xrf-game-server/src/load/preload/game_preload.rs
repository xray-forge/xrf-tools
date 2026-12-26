use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::ThreadPool;
use xrf_streaming::{LoadHandle, LoadPriority, LoadWorkers, StreamingPriority};

use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_preloaded::GameServerPreloaded;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_task::GameLoadTask;
use crate::session::game_level_loader::GameLevelLoader;

/// A level read as a load while the running game plays on, unheld: what the parts `P` show it by, read through the
/// level opened for the world, for a run showing the game to keep loaded beside the level played. Its simulated part is
/// not read, so no loop takes it. It reads under a handle of its own, behind the loads of the level played, unless a
/// travel to its level takes it over ([`Self::hurry`]). Dropped early, its read never starts where it has not, else
/// finishes alone with its result discarded.
pub(crate) struct GamePreload<P: GameLoadParts> {
  /// The level's name.
  name: String,
  reading: GameLoadTask<XrfResult<GameServerPreloaded<P>>>,
  handle: LoadHandle,
  started: Instant,
}

impl<P: GameLoadParts> GamePreload<P> {
  /// The priority a preload reads at: a level kept loaded, behind the one played.
  const PRIORITY: StreamingPriority = StreamingPriority::Low;

  /// Starts reading level `name` of `levels`, shown through the parts' run `host`, as a load of `workers` under a
  /// handle of its own, waking the runner through `waker` once it is read.
  pub(crate) fn start(
    levels: GameLevelLoader,
    host: Arc<P::Host>,
    name: String,
    workers: &LoadWorkers,
    waker: Waker,
  ) -> Self {
    let handle: LoadHandle = workers.create_handle();
    let workers: LoadWorkers = workers.with_handle(&handle);
    let (read, reader): (String, LoadWorkers) = (name.clone(), workers.clone());

    handle.set_priority(Self::PRIORITY);

    let reading: GameLoadTask<XrfResult<GameServerPreloaded<P>>> =
      GameLoadTask::submit(&workers, LoadPriority::Normal, waker, move |tell| {
        tell(Self::read(&levels, &host, read, reader.get_pool()));
      });

    Self {
      name,
      reading,
      handle,
      started: Instant::now(),
    }
  }

  /// Raises its read to the priority of a level shown, as a travel to its level waits for it.
  pub(crate) fn hurry(&self) {
    self.handle.set_priority(StreamingPriority::Highest);
  }

  /// Returns the name of the level it reads.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Tells the level in `notices` once read, or logs why it was not. Returns whether its read ended.
  pub(crate) fn advance(&self, notices: &mut Vec<GameServerNotice<P>>) -> bool {
    let read: Option<XrfResult<GameServerPreloaded<P>>> = self
      .reading
      .take(|_| true, || Err(XrfError::internal("reading the level panicked")))
      .pop();

    match read {
      Some(Ok(preloaded)) => {
        log::info!("Preloaded level '{}' read in {:.1?}", self.name, self.started.elapsed());
        notices.push(GameServerNotice::Preloaded(Box::new(preloaded)));

        true
      }
      Some(Err(error)) => {
        log::error!("The level '{}' was not preloaded: {error}", self.name);

        true
      }
      None => false,
    }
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
