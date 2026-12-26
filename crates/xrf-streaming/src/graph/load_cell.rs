use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// Slot for a load's value, shared by its producer, its readers and the loads waiting on it.
///
/// It settles once, with a value or with nothing, and then runs the continuations waiting on it.
pub(crate) struct LoadCell<T> {
  /// Name of the loaded thing for logs.
  what: &'static str,
  value: OnceLock<T>,
  is_settled: AtomicBool,
  /// Continuations to run on settling, emptied then.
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

  /// Returns the value, once settled with one.
  pub(crate) fn get(&self) -> Option<&T> {
    self.value.get()
  }

  pub(crate) fn is_settled(&self) -> bool {
    self.is_settled.load(Ordering::Acquire)
  }

  /// Settles the cell with `value`, `None` when the load gave none, then runs the waiting continuations on this thread.
  ///
  /// A second settle changes nothing.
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

  /// Consumes the cell and returns its value.
  pub(crate) fn into_value(self) -> Option<T> {
    self.value.into_inner()
  }

  /// Runs `continuation` at once when settled, else later on the thread that settles the cell.
  pub(crate) fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>) {
    let mut waiting: MutexGuard<'_, Vec<Box<dyn FnOnce() + Send>>> = self.lock_waiting();

    if self.is_settled() {
      drop(waiting);
      continuation();
    } else {
      waiting.push(continuation);
    }
  }

  // A poisoned lock is safe to use: the list holds whole boxed continuations only.
  fn lock_waiting(&self) -> MutexGuard<'_, Vec<Box<dyn FnOnce() + Send>>> {
    self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
