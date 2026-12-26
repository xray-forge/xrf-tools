use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::HashSet;

/// Labels of the windows whose page agreed to close.
#[derive(Default)]
pub struct WindowCloseApprovals {
  approved: Mutex<HashSet<String>>,
}

impl WindowCloseApprovals {
  /// Approves the next close request of `window`.
  pub fn approve(&self, window: &str) {
    self.lock().insert(window.to_owned());
  }

  /// Consumes the approval of `window` and returns whether there was one.
  pub fn take(&self, window: &str) -> bool {
    self.lock().remove(window)
  }

  /// Locks the approvals, ignoring poison: an entry is only added or removed whole.
  fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
    self.approved.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
