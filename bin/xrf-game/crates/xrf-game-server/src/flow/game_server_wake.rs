use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::task::{Wake, Waker};
use std::time::Duration;

/// The server's waker, which its loads and loop wake on news: a wake is kept until the next wait, so none is lost
/// between looks, and passed on to the run's own waker, so a run waiting on its window's events wakes too.
pub(crate) struct GameServerWake {
  is_woken: Mutex<bool>,
  woken: Condvar,
  /// The run's own waker; a no-op for a run that only waits on the server.
  waker: Waker,
}

impl GameServerWake {
  /// Creates the wake, passing each wake on to `waker`.
  pub(crate) fn new(waker: Waker) -> Self {
    Self {
      is_woken: Mutex::new(false),
      woken: Condvar::new(),
      waker,
    }
  }

  /// Waits for a wake since the last wait, or `timeout`, whichever comes first.
  pub(crate) fn wait(&self, timeout: Duration) {
    let guard: MutexGuard<'_, bool> = self.is_woken.lock().unwrap_or_else(PoisonError::into_inner);
    let (mut is_woken, _) = self
      .woken
      .wait_timeout_while(guard, timeout, |is_woken| !*is_woken)
      .unwrap_or_else(PoisonError::into_inner);

    *is_woken = false;
  }
}

impl Wake for GameServerWake {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    *self.is_woken.lock().unwrap_or_else(PoisonError::into_inner) = true;
    self.woken.notify_all();
    self.waker.wake_by_ref();
  }
}
