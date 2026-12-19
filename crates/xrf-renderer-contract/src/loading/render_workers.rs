use std::sync::Arc;

use xrf_job::parallel::ThreadPool;

/// The pool the renderer's loaders read and decode on: the application's own, handed in, so a level opening beside
/// other work shares one width rather than adding a pool the size of the machine.
#[derive(Clone)]
pub struct RenderWorkers {
  pool: Arc<ThreadPool>,
}

impl RenderWorkers {
  pub fn new(pool: Arc<ThreadPool>) -> Self {
    Self { pool }
  }

  /// How many threads the pool runs.
  pub fn get_width(&self) -> usize {
    self.pool.current_num_threads()
  }

  /// Runs `work` on the pool, returning at once; whatever parallel work it does runs on the same pool.
  pub fn spawn(&self, work: impl FnOnce() + Send + 'static) {
    self.pool.spawn(work);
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
