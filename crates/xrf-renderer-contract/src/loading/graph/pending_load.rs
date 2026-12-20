use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// A step waiting on its prerequisites: counted down as each settles, run by the thread that settles the last.
pub(crate) struct PendingLoad {
  remaining: AtomicUsize,
  step: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl PendingLoad {
  /// A step waiting on `prerequisites` loads, at least one.
  pub(crate) fn new(prerequisites: usize, step: Box<dyn FnOnce() + Send>) -> Self {
    Self {
      remaining: AtomicUsize::new(prerequisites),
      step: Mutex::new(Some(step)),
    }
  }

  /// Counts one prerequisite settled, running the step once the last has.
  pub(crate) fn settle_one(&self) {
    if self.remaining.fetch_sub(1, Ordering::AcqRel) != 1 {
      return;
    }

    let step: Option<Box<dyn FnOnce() + Send>> = self.step.lock().unwrap_or_else(PoisonError::into_inner).take();

    if let Some(step) = step {
      step();
    }
  }
}
