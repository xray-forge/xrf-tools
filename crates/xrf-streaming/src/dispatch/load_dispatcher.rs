use std::sync::Arc;
use std::thread::JoinHandle;

use xrf_job::parallel::ThreadPool;

use crate::dispatch::load_priority::LoadPriority;
use crate::dispatch::load_queue::LoadQueue;
use crate::handle::load_handle_state::LoadHandleState;

/// The thread that hands the workers' queued loads to their pool by priority, two rounds of the pool's width in flight
/// at most: one running, one waiting in the pool's own queue, so a worker that finishes a load takes the next at once,
/// and a load of a higher class waits behind one round at most.
///
/// It hands them over from outside the pool on purpose: a job spawned from one of the pool's threads goes to that
/// thread's own queue, which the pool runs before anything queued from outside, so loads that started their followers
/// would hold every other job on the pool back until the queue ran dry. A load whose handle's release drops it is
/// dropped as it starts where it was handed over before the release. Dropped, it lets go of the loads not handed over
/// yet and ends its thread, waiting for it unless the drop runs on that thread, as when a load dropped there held the
/// last workers.
pub(crate) struct LoadDispatcher {
  queue: Arc<LoadQueue>,
  thread: Option<JoinHandle<()>>,
}

impl LoadDispatcher {
  /// Starts handing loads to `pool`, those that stage held back while `staging_budget` bytes are staged.
  pub(crate) fn start(pool: Arc<ThreadPool>, staging_budget: u64) -> Self {
    let queue: Arc<LoadQueue> = Arc::new(LoadQueue::new(staging_budget));
    let bound: usize = pool.current_num_threads().max(1) * 2;
    let dispatched: Arc<LoadQueue> = Arc::clone(&queue);
    let thread: Option<JoinHandle<()>> = std::thread::Builder::new()
      .name("xrf-load-dispatch".into())
      .spawn(move || {
        while let Some(load) = dispatched.wait_next(bound) {
          let finished: Arc<LoadQueue> = Arc::clone(&dispatched);

          pool.spawn(move || {
            if !load.is_dropped() {
              (load.work)();
            }

            finished.finish();
          });
        }
      })
      .inspect_err(|error| log::error!("The loaders' dispatch cannot start, nothing will load: {error}"))
      .ok();

    Self { queue, thread }
  }

  pub(crate) fn submit(
    &self,
    handle: &Arc<LoadHandleState>,
    priority: LoadPriority,
    is_droppable: bool,
    is_staging: bool,
    work: Box<dyn FnOnce() + Send>,
  ) {
    self
      .queue
      .submit(Arc::clone(handle), priority, is_droppable, is_staging, work);
  }

  pub(crate) fn get_queue(&self) -> &Arc<LoadQueue> {
    &self.queue
  }
}

impl Drop for LoadDispatcher {
  fn drop(&mut self) {
    self.queue.close();

    if let Some(thread) = self.thread.take()
      && thread.thread().id() != std::thread::current().id()
    {
      let _ = thread.join();
    }
  }
}
