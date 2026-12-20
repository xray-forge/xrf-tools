use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// Where a load's value lands, shared by its producer, its readers and the loads waiting on it: empty until it
/// settles, then what it read, or nothing where it ended without answering, and the continuations waiting till then.
pub(crate) struct LoadCell<T> {
  /// What it reads, as logs name it.
  what: &'static str,
  value: OnceLock<T>,
  is_settled: AtomicBool,
  /// What runs once it settles; emptied as it does.
  waiting: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}

impl<T> LoadCell<T> {
  pub(crate) fn new(what: &'static str) -> Self {
    Self {
      what,
      value: OnceLock::new(),
      is_settled: AtomicBool::new(false),
      waiting: Mutex::new(Vec::new()),
    }
  }

  pub(crate) fn get_what(&self) -> &'static str {
    self.what
  }

  /// What it read, once settled with a value.
  pub(crate) fn get(&self) -> Option<&T> {
    self.value.get()
  }

  pub(crate) fn is_settled(&self) -> bool {
    self.is_settled.load(Ordering::Acquire)
  }

  /// Settles it with `value`, none where its load ended without answering, then runs what waited, on this thread. A
  /// cell settles once; a second settle changes nothing.
  pub(crate) fn settle(&self, value: Option<T>) {
    let waiting: Vec<Box<dyn FnOnce() + Send>> = {
      let mut waiting: MutexGuard<'_, Vec<Box<dyn FnOnce() + Send>>> = self.lock_waiting();

      if self.is_settled() {
        return;
      }

      if let Some(value) = value {
        let _ = self.value.set(value);
      }

      self.is_settled.store(true, Ordering::Release);
      std::mem::take(&mut *waiting)
    };

    for continuation in waiting {
      continuation();
    }
  }

  /// What it read, taken with the cell.
  pub(crate) fn into_value(self) -> Option<T> {
    self.value.into_inner()
  }

  /// Runs `continuation` once settled: at once where it is, else on the thread that settles it.
  pub(crate) fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>) {
    let mut waiting: MutexGuard<'_, Vec<Box<dyn FnOnce() + Send>>> = self.lock_waiting();

    if self.is_settled() {
      drop(waiting);
      continuation();
    } else {
      waiting.push(continuation);
    }
  }

  // The list holds only boxed continuations, each whole or not yet pushed, so a holder's panic leaves it sound.
  fn lock_waiting(&self) -> MutexGuard<'_, Vec<Box<dyn FnOnce() + Send>>> {
    self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
