use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// First panic of the process, the one a crash report tells, since later ones are often its echoes.
pub(crate) struct GameFirstPanic {
  is_claimed: AtomicBool,
  text: OnceLock<String>,
  /// Reason that it left no dump.
  dump_error: OnceLock<String>,
  is_reported: Mutex<bool>,
  reported: Condvar,
}

impl GameFirstPanic {
  /// Creates the place of a panic that has not come.
  pub(crate) const fn new() -> Self {
    Self {
      is_claimed: AtomicBool::new(false),
      text: OnceLock::new(),
      dump_error: OnceLock::new(),
      is_reported: Mutex::new(false),
      reported: Condvar::new(),
    }
  }

  /// Returns whether the calling thread's panic is the first. Ask before the slow capture of its backtrace, or a second
  /// thread's panic could end the process meanwhile.
  pub(crate) fn claim(&self) -> bool {
    !self.is_claimed.swap(true, Ordering::AcqRel)
  }

  /// Keeps the claimed panic as logged.
  pub(crate) fn keep(&self, text: String) -> &str {
    self.text.get_or_init(|| text)
  }

  /// Keeps the reason that the panic left no dump.
  pub(crate) fn keep_dump_error(&self, error: String) {
    let _ = self.dump_error.set(error);
  }

  /// Returns the reason that the panic left no dump, if one was asked for and failed.
  pub(crate) fn get_dump_error(&self) -> Option<&str> {
    self.dump_error.get().map(String::as_str)
  }

  /// Returns the panic as logged, once it is kept.
  pub(crate) fn get(&self) -> Option<&str> {
    self.text.get().map(String::as_str)
  }

  /// Lets the threads go that wait for the panic's report.
  pub(crate) fn finish(&self) {
    *self.is_reported.lock().unwrap_or_else(PoisonError::into_inner) = true;
    self.reported.notify_all();
  }

  /// Waits until the panic is reported, for at most `limit`.
  pub(crate) fn wait(&self, limit: Duration) {
    let is_reported: MutexGuard<'_, bool> = self.is_reported.lock().unwrap_or_else(PoisonError::into_inner);

    drop(
      self
        .reported
        .wait_timeout_while(is_reported, limit, |is_reported| !*is_reported),
    );
  }
}
