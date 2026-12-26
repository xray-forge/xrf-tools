use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};

/// Load in progress, and the thread running it.
#[derive(Debug)]
pub(crate) struct XrayCacheFlight {
  pub(super) owner: ThreadId,
  is_finished: Mutex<bool>,
  finished: Condvar,
}

impl XrayCacheFlight {
  /// Blocks until the owner is done, or returns at once when it already is.
  ///
  /// A finish between receiving this flight and waiting on it is not missed, because the owner sets the flag before
  /// notifying.
  pub(crate) fn wait(&self) {
    let mut is_finished = self.lock();

    while !*is_finished {
      is_finished = self.finished.wait(is_finished).unwrap_or_else(PoisonError::into_inner);
    }
  }

  pub(super) fn new() -> Self {
    Self {
      owner: thread::current().id(),
      is_finished: Mutex::new(false),
      finished: Condvar::new(),
    }
  }

  pub(super) fn finish(&self) {
    *self.lock() = true;

    self.finished.notify_all();
  }

  fn lock(&self) -> MutexGuard<'_, bool> {
    self.is_finished.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
