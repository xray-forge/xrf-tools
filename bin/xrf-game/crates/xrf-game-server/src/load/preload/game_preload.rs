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

/// Level read while the running game plays on, to keep loaded beside the played one. Only its session and the parts `P`
/// that show it are read, not its simulated part.
///
/// It reads behind the played level's loads until a level change takes it over ([`Self::hurry`]). Dropped early, a read
/// that has not started never runs, and a running one finishes with its result discarded.
pub(crate) struct GamePreload<P: GameLoadParts> {
  /// Name of the level.
  name: String,
  reading: GameLoadTask<XrfResult<GameServerPreloaded<P>>>,
  handle: LoadHandle,
  started: Instant,
}

impl<P: GameLoadParts> GamePreload<P> {
  /// Priority of a preload, below the loads of the played level.
  const PRIORITY: StreamingPriority = StreamingPriority::Low;

  /// Starts reading level `name` of `levels` on `workers`, with its view parts read through `host`. Wakes `waker` once
  /// read.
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

  /// Raises the read to the priority of a shown level, for a level change that waits for it.
  pub(crate) fn hurry(&self) {
    self.handle.set_priority(StreamingPriority::Highest);
  }

  /// Returns the name of the level.
  pub(crate) fn get_name(&self) -> &str {
    &self.name
  }

  /// Adds the level to `notices` once read, or logs its failure. Returns whether the read has ended.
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

  /// Reads level `name` and the parts that show it through `host`, on `pool`.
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
