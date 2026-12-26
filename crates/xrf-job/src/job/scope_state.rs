use std::sync::atomic::{AtomicU64, Ordering};

use crate::progress::{ProgressScope, ProgressUnit};

/// State of one entered scope.
///
/// The code doing the work holds it directly, so counting a unit takes no lock on the stack.
pub(crate) struct ScopeState {
  id: String,
  unit: ProgressUnit,
  total: Option<u64>,
  /// Units done. Accessed relaxed, as nothing is published through it.
  completed: AtomicU64,
}

impl ScopeState {
  pub(crate) fn new(id: String, unit: ProgressUnit, total: Option<u64>) -> Self {
    Self {
      id,
      unit,
      total,
      completed: AtomicU64::new(0),
    }
  }

  /// Counts `units` as done.
  pub(crate) fn advance_by(&self, units: u64) {
    self.completed.fetch_add(units, Ordering::Relaxed);
  }

  pub(crate) fn get_completed(&self) -> u64 {
    self.completed.load(Ordering::Relaxed)
  }

  pub(crate) fn describe(&self) -> ProgressScope {
    ProgressScope {
      id: self.id.clone(),
      completed: self.get_completed(),
      total: self.total,
      unit: self.unit,
    }
  }
}
