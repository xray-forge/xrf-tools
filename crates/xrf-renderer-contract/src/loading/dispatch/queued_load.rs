use std::cmp::{Ordering, Reverse};

use crate::loading::dispatch::load_priority::LoadPriority;

/// One load waiting in the workers' queue, ordered to come out of a max-heap first when its class is higher, or within
/// one class when it was submitted earlier.
pub(crate) struct QueuedLoad {
  pub priority: LoadPriority,
  /// Its place among every load submitted.
  pub sequence: u64,
  pub work: Box<dyn FnOnce() + Send>,
}

impl QueuedLoad {
  fn get_key(&self) -> (Reverse<LoadPriority>, Reverse<u64>) {
    (Reverse(self.priority), Reverse(self.sequence))
  }
}

impl PartialEq for QueuedLoad {
  fn eq(&self, other: &Self) -> bool {
    self.get_key() == other.get_key()
  }
}

impl Eq for QueuedLoad {}

impl PartialOrd for QueuedLoad {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for QueuedLoad {
  fn cmp(&self, other: &Self) -> Ordering {
    self.get_key().cmp(&other.get_key())
  }
}
