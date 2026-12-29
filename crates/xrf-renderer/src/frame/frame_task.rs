use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};

use xrf_job::parallel::ThreadPool;

/// Work of a task; its argument tells whether it runs on a pool worker and may spread over the pool.
type FrameTaskWork<T> = Box<dyn FnOnce(bool) -> T + Send>;

/// Work a frame waits for, run by a free worker or by the thread that joins it, whichever comes first.
///
/// Other work queued on the pool, such as the application's loaders, therefore cannot delay the frame.
pub(crate) struct FrameTask<T> {
  work: Arc<Mutex<Option<FrameTaskWork<T>>>>,
  receiver: Receiver<T>,
}

impl<T: Send + 'static> FrameTask<T> {
  /// Offers `work` to the pool; a worker that takes it may spread it over the pool.
  pub(crate) fn start(pool: &ThreadPool, work: impl FnOnce(bool) -> T + Send + 'static) -> Self {
    let work: Arc<Mutex<Option<FrameTaskWork<T>>>> = Arc::new(Mutex::new(Some(Box::new(work))));
    let offered: Arc<Mutex<Option<FrameTaskWork<T>>>> = Arc::clone(&work);
    let (sender, receiver) = mpsc::channel();

    pool.spawn(move || {
      if let Some(work) = Self::claim(&offered) {
        let _ = sender.send(work(true));
      }
    });

    Self { work, receiver }
  }

  /// Returns the result, running the work here without spreading it when no worker has taken it yet, and waiting
  /// otherwise.
  ///
  /// Returns `None` when a worker took the work and ended without a result.
  pub(crate) fn join(self) -> Option<T> {
    match Self::claim(&self.work) {
      Some(work) => Some(work(false)),
      None => self.receiver.recv().ok(),
    }
  }

  /// Takes the work if nobody else has.
  fn claim(work: &Mutex<Option<FrameTaskWork<T>>>) -> Option<FrameTaskWork<T>> {
    work.lock().unwrap_or_else(PoisonError::into_inner).take()
  }
}

impl<T> Drop for FrameTask<T> {
  /// Drops work that no worker has taken, so an unjoined task does not run later.
  fn drop(&mut self) {
    drop(self.work.lock().unwrap_or_else(PoisonError::into_inner).take());
  }
}
