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
/// not read, so no loop takes it. It reads under a handle of its own, behind the loads of the level played, while no
/// travel to its level waits for it. Dropped early, its read never starts where it has not, else finishes alone with
/// its result discarded.
pub(crate) struct GamePreload<P: GameLoadParts> {
  /// The level's name.
  name: String,
  reading: GameLoadTask<XrfResult<GameServerPreloaded<P>>>,
  handle: LoadHandle,
  /// Whether a travel to its level waits for it, to enter it once read.
  is_joined: bool,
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
      is_joined: false,
      started: Instant::now(),
    }
  }

  /// Has a travel to its level wait for it, its read raised to the priority of a level shown, as the player waits.
  pub(crate) fn join(&mut self) {
    self.is_joined = true;
    self.handle.set_priority(StreamingPriority::Highest);
  }

  /// Has no travel wait for it any more, its read back to a preload's priority.
  pub(crate) fn leave(&mut self) {
    self.is_joined = false;
    self.handle.set_priority(Self::PRIORITY);
  }

  /// Whether a travel to its level waits for it.
  pub(crate) fn is_joined(&self) -> bool {
    self.is_joined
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
        log::info!("Preloaded level '{}' read in {:.1?}", self.name, self.started.elapsed());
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
