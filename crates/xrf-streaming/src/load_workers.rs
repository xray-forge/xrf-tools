use std::sync::{Arc, Weak};

use xrf_job::parallel::ThreadPool;

use crate::dispatch::load_dispatcher::LoadDispatcher;
use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::staging_budget::StagingBudget;
use crate::graph::load_cell::LoadCell;
use crate::graph::load_node::LoadNode;
use crate::graph::load_prerequisite::LoadPrerequisite;
use crate::graph::load_producer::LoadProducer;
use crate::graph::pending_load::PendingLoad;
use crate::handle::load_handle::LoadHandle;
use crate::handle::load_handle_state::LoadHandleState;
use crate::handle::streaming_priority::StreamingPriority;

/// Worker pool every loader reads and decodes on, and the load queue its clones share.
///
/// The pool is the application's own, so loads and other work share one width. Loads run by handle priority
/// (`LoadHandle`), then class (`LoadPriority`), then submission order, and other work on the pool waits behind two
/// rounds of loads at most. Loads under no handle take the workers' own, at `Highest` priority and never released.
#[derive(Clone)]
pub struct LoadWorkers {
  pool: Arc<ThreadPool>,
  dispatcher: Arc<LoadDispatcher>,
  /// Handle these workers' loads go under.
  handle: Arc<LoadHandleState>,
}

impl LoadWorkers {
  /// Default budget of bytes staged at once.
  ///
  /// It is above the 0.2 GB a large level was measured to stage at its peak, and a small share of a 6 GB card's budget.
  pub const STAGING_BUDGET: u64 = 256 * 1024 * 1024;

  /// Creates workers on `pool` with the default [`Self::STAGING_BUDGET`].
  pub fn new(pool: Arc<ThreadPool>) -> Self {
    Self::with_staging_budget(pool, Self::STAGING_BUDGET)
  }

  /// Creates workers on `pool` with a staging budget of `bytes`; see [`StagingBudget`].
  pub fn with_staging_budget(pool: Arc<ThreadPool>, bytes: u64) -> Self {
    Self {
      dispatcher: Arc::new(LoadDispatcher::start(Arc::clone(&pool), bytes)),
      pool,
      handle: Arc::new(LoadHandleState::root()),
    }
  }

  /// Returns the staging budget shared by every clone.
  pub fn get_staging_budget(&self) -> StagingBudget {
    StagingBudget::new(Arc::downgrade(self.dispatcher.get_queue()))
  }

  /// Creates a handle nested in these workers' own, following its priority until it sets one and released with it.
  ///
  /// Loads go under it through [`Self::with_handle`].
  pub fn create_handle(&self) -> LoadHandle {
    LoadHandle::new(Arc::new(LoadHandleState::within(
      Arc::clone(&self.handle),
      Arc::downgrade(self.dispatcher.get_queue()),
    )))
  }

  /// Returns workers that queue their loads, and those of their continuations, under `handle`.
  ///
  /// The handle must come from these workers or their clones.
  pub fn with_handle(&self, handle: &LoadHandle) -> Self {
    Self {
      pool: Arc::clone(&self.pool),
      dispatcher: Arc::clone(&self.dispatcher),
      handle: Arc::clone(handle.get_state()),
    }
  }

  /// Returns the current priority of the handle.
  pub fn get_priority(&self) -> StreamingPriority {
    self.handle.get_priority()
  }

  /// Returns the number of pool threads.
  pub fn get_width(&self) -> usize {
    self.pool.current_num_threads()
  }

  /// Queues `work` on the pool and returns at once; parallel work it does runs on the same pool.
  ///
  /// It is dropped unrun when its handle is released before it starts, or when the last clone drops while it is queued.
  /// Use [`Self::launch`] for a result that loads of other handles may read.
  pub fn submit(&self, priority: LoadPriority, work: impl FnOnce() + Send + 'static) {
    self
      .dispatcher
      .submit(&self.handle, priority, true, false, Box::new(work));
  }

  /// Queues `work` once every load in `prerequisites` settled, and returns its node at once.
  ///
  /// The work reads its inputs from the nodes it captured, any of which may have settled with nothing. It runs even
  /// after its handle is released. When the last clone of the workers drops first, it never runs and settles with
  /// nothing.
  pub fn launch<T: Send + Sync + 'static>(
    &self,
    priority: LoadPriority,
    what: &'static str,
    prerequisites: &[&dyn LoadPrerequisite],
    work: impl FnOnce() -> T + Send + 'static,
  ) -> LoadNode<T> {
    self.launch_as(priority, what, prerequisites, false, work)
  }

  /// Launches `work` as [`Self::launch`] does, holding it in the queue while the staged bytes reach the budget.
  ///
  /// The work must reserve its own bytes from [`Self::get_staging_budget`] once it staged them.
  pub fn launch_staged<T: Send + Sync + 'static>(
    &self,
    priority: LoadPriority,
    what: &'static str,
    prerequisites: &[&dyn LoadPrerequisite],
    work: impl FnOnce() -> T + Send + 'static,
  ) -> LoadNode<T> {
    self.launch_as(priority, what, prerequisites, true, work)
  }

  fn launch_as<T: Send + Sync + 'static>(
    &self,
    priority: LoadPriority,
    what: &'static str,
    prerequisites: &[&dyn LoadPrerequisite],
    is_staging: bool,
    work: impl FnOnce() -> T + Send + 'static,
  ) -> LoadNode<T> {
    let cell: Arc<LoadCell<T>> = Arc::new(LoadCell::new(what));
    let producer: LoadProducer<T> = LoadProducer::new(Arc::clone(&cell));

    self.after(prerequisites, move |workers| {
      let settle: Box<dyn FnOnce() + Send> = Box::new(move || {
        let made: T = {
          let _zone = xrf_profiler::Scope::enter(what);

          work()
        };

        producer.settle(made);
      });

      workers
        .dispatcher
        .submit(&workers.handle, priority, false, is_staging, settle);
    });

    LoadNode::new(cell)
  }

  /// Runs `then` once every load in `prerequisites` settled: at once when all have, else on the thread that settles the
  /// last.
  ///
  /// It runs inside a load, so it may only queue loads on the workers it is given, never read or wait. Those workers
  /// are held weakly, so once they are gone it never runs.
  pub fn after(&self, prerequisites: &[&dyn LoadPrerequisite], then: impl FnOnce(&Self) + Send + 'static) {
    let pool: Weak<ThreadPool> = Arc::downgrade(&self.pool);
    let dispatcher: Weak<LoadDispatcher> = Arc::downgrade(&self.dispatcher);
    let handle: Arc<LoadHandleState> = Arc::clone(&self.handle);
    let step = move || {
      if let (Some(pool), Some(dispatcher)) = (pool.upgrade(), dispatcher.upgrade()) {
        then(&Self {
          pool,
          dispatcher,
          handle,
        });
      }
    };

    if prerequisites.is_empty() {
      step();

      return;
    }

    let pending: Arc<PendingLoad> = Arc::new(PendingLoad::new(prerequisites.len(), Box::new(step)));

    for prerequisite in prerequisites {
      let pending: Arc<PendingLoad> = Arc::clone(&pending);

      prerequisite.when_settled(Box::new(move || pending.settle_one()));
    }
  }

  /// Runs `work` on the pool while the calling thread waits, and returns its result.
  pub fn install<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R {
    self.pool.install(work)
  }

  /// Returns the pool itself.
  pub fn get_pool(&self) -> &Arc<ThreadPool> {
    &self.pool
  }
}
