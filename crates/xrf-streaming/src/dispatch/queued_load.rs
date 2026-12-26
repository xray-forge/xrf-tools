use std::cmp::{Ordering, Reverse};
use std::sync::Arc;

use crate::dispatch::load_priority::LoadPriority;
use crate::handle::load_handle_state::LoadHandleState;
use crate::handle::streaming_priority::StreamingPriority;

/// Load waiting in the queue, ordered for a max-heap by handle priority, then class, then submission order.
pub(crate) struct QueuedLoad {
  pub handle: Arc<LoadHandleState>,
  /// Handle priority when the queue last keyed the load.
  pub streaming: StreamingPriority,
  pub priority: LoadPriority,
  /// Whether releasing the handle drops the load: true when submitted, false when launched, as others may read its
  /// node.
  pub is_droppable: bool,
  /// Position among all submitted loads.
  pub sequence: u64,
  pub work: Box<dyn FnOnce() + Send>,
}

impl QueuedLoad {
  /// Returns whether the load is dropped unrun, being droppable and its handle released.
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
