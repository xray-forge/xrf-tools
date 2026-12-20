use std::sync::Arc;
use std::thread::JoinHandle;

use xrf_job::parallel::ThreadPool;

use crate::loading::dispatch::load_priority::LoadPriority;
use crate::loading::dispatch::load_queue::LoadQueue;

/// The thread that hands the workers' queued loads to their pool by priority, two rounds of the pool's width in flight
/// at most: one running, one waiting in the pool's own queue, so a worker that finishes a load takes the next at once,
/// and a load of a higher class waits behind one round at most.
///
/// It hands them over from outside the pool on purpose: a job spawned from one of the pool's threads goes to that
/// thread's own queue, which the pool runs before anything queued from outside, so loads that started their followers
/// would hold every other job on the pool back until the queue ran dry. Dropped, it lets go of the loads not handed
/// over yet and ends its thread.
pub(crate) struct LoadDispatcher {
  queue: Arc<LoadQueue>,
  thread: Option<JoinHandle<()>>,
}

impl LoadDispatcher {
  pub(crate) fn start(pool: Arc<ThreadPool>) -> Self {
    let queue: Arc<LoadQueue> = Arc::new(LoadQueue::default());
    let bound: usize = pool.current_num_threads().max(1) * 2;
    let dispatched: Arc<LoadQueue> = Arc::clone(&queue);
    let thread: Option<JoinHandle<()>> = std::thread::Builder::new()
      .name("xrf-load-dispatch".into())
      .spawn(move || {
        while let Some(work) = dispatched.wait_next(bound) {
          let finished: Arc<LoadQueue> = Arc::clone(&dispatched);

          pool.spawn(move || {
            work();
            finished.finish();
          });
        }
      })
      .inspect_err(|error| log::error!("The loaders' dispatch cannot start, nothing will load: {error}"))
      .ok();

    Self { queue, thread }
  }

  pub(crate) fn submit(&self, priority: LoadPriority, work: Box<dyn FnOnce() + Send>) {
    self.queue.submit(priority, work);
  }
}

impl Drop for LoadDispatcher {
  fn drop(&mut self) {
    self.queue.close();

    if let Some(thread) = self.thread.take() {
      let _ = thread.join();
    }
  }
}
