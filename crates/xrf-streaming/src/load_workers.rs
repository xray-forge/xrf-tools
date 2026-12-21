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

/// The pool every loader reads and decodes on, the renderer's, the world's and the level source's alike: the
/// application's own, handed in, so a level opening beside other work shares one width rather than adding a pool the
/// size of the machine.
///
/// Every loader submits its loads through it, under a handle (`LoadHandle`) and with a class (`LoadPriority`), into one
/// queue its clones share: the loads of a level shown run ahead of those of a level kept loaded, a level's longest
/// loads start ahead of the hundreds queued before them, and one bound holds every loader together, so other work on
/// the pool waits behind two rounds of loads at most (`LoadDispatcher`). A load that takes others as inputs is queued
/// only once they settled (`launch`), so none waits for another inside the pool. Loads submitted under no handle take
/// the workers' own, at the highest priority, as a level shown has, and never released.
#[derive(Clone)]
pub struct LoadWorkers {
  pool: Arc<ThreadPool>,
  dispatcher: Arc<LoadDispatcher>,
  /// The handle its loads go under.
  handle: Arc<LoadHandleState>,
}

impl LoadWorkers {
  /// The bytes its loads may hold staged at once by default (`StagingBudget`): above the 0.2 GB a large level was
  /// measured to stage at its peak, so a level loading alone rarely waits on it, and a small share of a 6 GB card's
  /// budget, so several levels loading at once or a slow frame recording their copies stage no more.
  pub const STAGING_BUDGET: u64 = 256 * 1024 * 1024;

  /// Workers on `pool` within the default [`Self::STAGING_BUDGET`].
  pub fn new(pool: Arc<ThreadPool>) -> Self {
    Self::with_staging_budget(pool, Self::STAGING_BUDGET)
  }

  /// Workers on `pool` whose loads hold at most about `bytes` staged at once (`StagingBudget`).
  pub fn with_staging_budget(pool: Arc<ThreadPool>, bytes: u64) -> Self {
    Self {
      dispatcher: Arc::new(LoadDispatcher::start(Arc::clone(&pool), bytes)),
      pool,
      handle: Arc::new(LoadHandleState::root()),
    }
  }

  /// The staging budget its clones share, which a load that stages reserves its staging buffers' bytes from.
  pub fn get_staging_budget(&self) -> StagingBudget {
    StagingBudget::new(Arc::downgrade(self.dispatcher.get_queue()))
  }

  /// A handle within the one these workers' loads go under, following its priority until it sets its own and released
  /// with it; loads go under it through [`Self::with_handle`].
  pub fn create_handle(&self) -> LoadHandle {
    LoadHandle::new(Arc::new(LoadHandleState::within(
      Arc::clone(&self.handle),
      Arc::downgrade(self.dispatcher.get_queue()),
    )))
  }

  /// These workers submitting and launching under `handle`, one these workers or their clones made, as do the loads
  /// queued from what runs after their loads (`after`).
  pub fn with_handle(&self, handle: &LoadHandle) -> Self {
    Self {
      pool: Arc::clone(&self.pool),
      dispatcher: Arc::clone(&self.dispatcher),
      handle: Arc::clone(handle.get_state()),
    }
  }

  /// The priority its loads run at now: its handle's.
  pub fn get_priority(&self) -> StreamingPriority {
    self.handle.get_priority()
  }

  /// How many threads the pool runs.
  pub fn get_width(&self) -> usize {
    self.pool.current_num_threads()
  }

  /// Queues `work` to run on the pool by its handle's priority and its own, returning at once; whatever parallel work
  /// it does runs on the same pool. It is the submitter's alone: once its handle is released it is dropped unrun where
  /// it has not started, as are loads still queued when the last clone goes. A load whose result loads of other handles
  /// may read is launched instead.
  pub fn submit(&self, priority: LoadPriority, work: impl FnOnce() + Send + 'static) {
    self
      .dispatcher
      .submit(&self.handle, priority, true, false, Box::new(work));
  }

  /// Launches `work` to run on the pool by its handle's priority and its own once every load in `prerequisites`
  /// settled, returning its node at once: the work reads its inputs from the nodes it captured, each read or settled
  /// with nothing. It runs whatever becomes of its handle, as other handles' loads may read its node; one still waiting
  /// when the last clone of the workers goes never runs, settling with nothing.
  pub fn launch<T: Send + Sync + 'static>(
    &self,
    priority: LoadPriority,
    what: &'static str,
    prerequisites: &[&dyn LoadPrerequisite],
    work: impl FnOnce() -> T + Send + 'static,
  ) -> LoadNode<T> {
    self.launch_as(priority, what, prerequisites, false, work)
  }

  /// Launches `work` as [`Self::launch`] does, as a load that stages for the GPU: it waits in the queue while the bytes
  /// reserved staged reach the budget (`get_staging_budget`), and reserves its own once it staged them.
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
      let settle: Box<dyn FnOnce() + Send> = Box::new(move || producer.settle(work()));

      workers
        .dispatcher
        .submit(&workers.handle, priority, false, is_staging, settle);
    });

    LoadNode::new(cell)
  }

  /// Runs `then` once every load in `prerequisites` settled, at once where none waits, else on the thread that settles
  /// the last, handing it the workers to queue loads on. It only queues, never reads or waits, as it runs inside a
  /// load. The workers it hands submit under these workers' handle. It holds the workers weakly, so a step waiting
  /// keeps no queue alive; once they are gone it never runs.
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

  /// Runs `work` on the pool and returns its result, the calling thread waiting: for a thread off the pool whose
  /// parallel work the pool's width should bound rather than one thread.
  pub fn install<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R {
    self.pool.install(work)
  }

  /// The pool itself, for the frame's work where the frame's own pool did not start, and for a load whose work keeps
  /// the pool it ran on.
  pub fn get_pool(&self) -> &Arc<ThreadPool> {
    &self.pool
  }
}
