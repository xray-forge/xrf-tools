use std::cmp::{Ordering, Reverse};
use std::sync::Arc;

use crate::dispatch::load_priority::LoadPriority;
use crate::handle::load_handle_state::LoadHandleState;
use crate::handle::streaming_priority::StreamingPriority;

/// One load waiting in the workers' queue, ordered to come out of a max-heap first by its handle's priority as last
/// keyed, then its class, then the order it was submitted in.
pub(crate) struct QueuedLoad {
  pub handle: Arc<LoadHandleState>,
  /// Its handle's priority when the queue last keyed it.
  pub streaming: StreamingPriority,
  pub priority: LoadPriority,
  /// Whether its handle's release drops it: a submitted load's, never a launched one's, whose node others may read.
  pub is_droppable: bool,
  /// Its place among every load submitted.
  pub sequence: u64,
  pub work: Box<dyn FnOnce() + Send>,
}

impl QueuedLoad {
  /// Whether it is dropped unrun: its own handle's alone, and that handle released.
  pub(crate) fn is_dropped(&self) -> bool {
    self.is_droppable && self.handle.is_released()
  }

  fn get_key(&self) -> (Reverse<StreamingPriority>, Reverse<LoadPriority>, Reverse<u64>) {
    (Reverse(self.streaming), Reverse(self.priority), Reverse(self.sequence))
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
