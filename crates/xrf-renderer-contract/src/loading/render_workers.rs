use std::sync::Arc;

use xrf_job::parallel::ThreadPool;

use crate::loading::load_dispatcher::LoadDispatcher;
use crate::loading::load_priority::LoadPriority;

/// The pool the renderer's loaders read and decode on: the application's own, handed in, so a level opening beside
/// other work shares one width rather than adding a pool the size of the machine.
///
/// Every loader submits its loads through it, with a class (`LoadPriority`), into one queue its clones share: a level's
/// longest loads start ahead of the hundreds queued before them, and one bound holds every loader together, so other
/// work on the pool waits behind two rounds of loads at most (`LoadDispatcher`).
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
