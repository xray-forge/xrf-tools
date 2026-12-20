use std::sync::{Arc, Weak};

use xrf_job::parallel::ThreadPool;

use crate::loading::dispatch::load_dispatcher::LoadDispatcher;
use crate::loading::dispatch::load_priority::LoadPriority;
use crate::loading::graph::load_cell::LoadCell;
use crate::loading::graph::load_node::LoadNode;
use crate::loading::graph::load_prerequisite::LoadPrerequisite;
use crate::loading::graph::load_producer::LoadProducer;
use crate::loading::graph::pending_load::PendingLoad;

/// The pool the renderer's loaders read and decode on: the application's own, handed in, so a level opening beside
/// other work shares one width rather than adding a pool the size of the machine.
///
/// Every loader submits its loads through it, with a class (`LoadPriority`), into one queue its clones share: a level's
/// longest loads start ahead of the hundreds queued before them, and one bound holds every loader together, so other
/// work on the pool waits behind two rounds of loads at most (`LoadDispatcher`). A load that takes others as inputs is
/// queued only once they settled (`launch`), so none waits for another inside the pool.
#[derive(Clone)]
pub struct RenderWorkers {
  pool: Arc<ThreadPool>,
  dispatcher: Arc<LoadDispatcher>,
}

impl RenderWorkers {
  pub fn new(pool: Arc<ThreadPool>) -> Self {
    Self {
      dispatcher: Arc::new(LoadDispatcher::start(Arc::clone(&pool))),
      pool,
    }
  }

  /// How many threads the pool runs.
  pub fn get_width(&self) -> usize {
    self.pool.current_num_threads()
  }

  /// Queues `work` to run on the pool by its `priority`, returning at once; whatever parallel work it does runs on the
  /// same pool. Loads still queued when the last clone goes never run.
  pub fn submit(&self, priority: LoadPriority, work: impl FnOnce() + Send + 'static) {
    self.dispatcher.submit(priority, Box::new(work));
  }

  /// Launches `work` to run on the pool by its `priority` once every load in `prerequisites` settled, returning its node
  /// at once: the work reads its inputs from the nodes it captured, each read or settled with nothing. A load still
  /// waiting when the last clone of the workers goes never runs, settling with nothing.
  pub fn launch<T: Send + Sync + 'static>(
    &self,
    priority: LoadPriority,
    what: &'static str,
    prerequisites: &[&dyn LoadPrerequisite],
    work: impl FnOnce() -> T + Send + 'static,
  ) -> LoadNode<T> {
    let cell: Arc<LoadCell<T>> = Arc::new(LoadCell::new(what));
    let producer: LoadProducer<T> = LoadProducer::new(Arc::clone(&cell));

    self.after(prerequisites, move |workers| {
      workers.submit(priority, move || producer.settle(work()));
    });

    LoadNode::new(cell)
  }

  /// Runs `then` once every load in `prerequisites` settled, at once where none waits, else on the thread that settles
  /// the last, handing it the workers to queue loads on. It only queues, never reads or waits, as it runs inside a load.
  /// It holds the workers weakly, so a step waiting keeps no queue alive; once they are gone it never runs.
  pub fn after(&self, prerequisites: &[&dyn LoadPrerequisite], then: impl FnOnce(&Self) + Send + 'static) {
    let pool: Weak<ThreadPool> = Arc::downgrade(&self.pool);
    let dispatcher: Weak<LoadDispatcher> = Arc::downgrade(&self.dispatcher);
    let step = move || {
      if let (Some(pool), Some(dispatcher)) = (pool.upgrade(), dispatcher.upgrade()) {
        then(&Self { pool, dispatcher });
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

  /// The pool itself, for the frame's work where the frame's own pool did not start.
  pub fn get_pool(&self) -> &ThreadPool {
    &self.pool
  }
}
