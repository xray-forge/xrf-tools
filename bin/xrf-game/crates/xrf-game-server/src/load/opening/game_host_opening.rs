use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;

use xrf_cache::DerivedDataCache;
use xrf_error::{XrfError, XrfResult};
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_task::GameLoadTask;
use crate::load::opening::game_run_host::GameRunHost;

/// Run's host opening on its own thread before any game, for a menu that shows what the tree defines. It holds nothing
/// and shows no loading view. Dropped early, the thread finishes and its result is discarded.
pub(crate) struct GameHostOpening<P: GameLoadParts> {
  task: GameLoadTask<XrfResult<GameRunHost<P>>>,
}

impl<P: GameLoadParts> GameHostOpening<P> {
  /// Starts opening the host of the tree at `root` on `workers`, with its `derived_data`. Its end wakes `waker`.
  pub(crate) fn start(
    root: PathBuf,
    derived_data: Option<Arc<dyn DerivedDataCache>>,
    workers: &LoadWorkers,
    waker: Waker,
  ) -> Self {
    let reader: LoadWorkers = workers.clone();
    let task: GameLoadTask<XrfResult<GameRunHost<P>>> = GameLoadTask::submit(
      workers,
      LoadPriority::Critical,
      waker,
      move |tell: &dyn Fn(XrfResult<GameRunHost<P>>)| {
        let progress: GameLoadProgress = GameLoadProgress::new(&[GameLoadStage::Tree]);

        tell(GameRunHost::open(&root, derived_data, reader.get_pool(), &progress, |_, _| ()).map(|(host, ())| host));
      },
    );

    Self { task }
  }

  /// Takes the host or the reason it did not open, once; `None` while it opens.
  pub(crate) fn take(&self) -> Option<XrfResult<GameRunHost<P>>> {
    self
      .task
      .take(|_| true, || Err(XrfError::internal("opening the game's tree panicked")))
      .pop()
  }
}
