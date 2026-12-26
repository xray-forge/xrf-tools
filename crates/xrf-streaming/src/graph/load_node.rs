use std::sync::Arc;

use crate::graph::load_cell::LoadCell;
use crate::graph::load_prerequisite::LoadPrerequisite;
use crate::graph::pending_load::PendingLoad;

/// Result of a launched load, shared by every clone and readable by the loads that take it as an input.
///
/// It settles once: with a value, or with none when the work never ran or ended without one.
pub struct LoadNode<T> {
  cell: Arc<LoadCell<T>>,
}

impl<T> LoadNode<T> {
  pub(crate) fn new(cell: Arc<LoadCell<T>>) -> Self {
    Self { cell }
  }

  /// Returns the name of the loaded thing for logs.
  pub fn get_what(&self) -> &'static str {
    self.cell.get_what()
  }

  /// Returns the value; `None` while pending and when the load settled with nothing.
  pub fn get(&self) -> Option<&T> {
    self.cell.get()
  }

  /// Returns whether the load has yet to settle.
  pub fn is_pending(&self) -> bool {
    !self.cell.is_settled()
  }

  /// Moves the value out when this is the last handle; `None` when the load settled with nothing.
  ///
  /// # Errors
  ///
  /// Returns the node back while another handle holds it, as its producer does for a moment after settling.
  pub fn into_value(self) -> Result<Option<T>, Self> {
    Arc::try_unwrap(self.cell)
      .map(|cell| cell.into_value())
      .map_err(|cell| Self { cell })
  }
}

impl<T> Clone for LoadNode<T> {
  fn clone(&self) -> Self {
    Self {
      cell: Arc::clone(&self.cell),
    }
  }
}

impl<T: Send + Sync> LoadPrerequisite for LoadNode<T> {
  fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>) {
    self.cell.when_settled(continuation);
  }
}

/// Loads taken together as one input, settled once all of them are; an empty list is settled at once.
impl<T: Send + Sync> LoadPrerequisite for Vec<LoadNode<T>> {
  fn when_settled(&self, continuation: Box<dyn FnOnce() + Send>) {
    if self.is_empty() {
      continuation();

      return;
    }

    let pending: Arc<PendingLoad> = Arc::new(PendingLoad::new(self.len(), continuation));

    for node in self {
      let pending: Arc<PendingLoad> = Arc::clone(&pending);

      node.cell.when_settled(Box::new(move || pending.settle_one()));
    }
  }
}
