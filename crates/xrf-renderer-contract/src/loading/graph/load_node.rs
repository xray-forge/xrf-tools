use std::sync::Arc;

use crate::loading::graph::load_cell::LoadCell;
use crate::loading::graph::load_prerequisite::LoadPrerequisite;

/// A load launched on the workers (`RenderWorkers::launch`): what it read once it settles, shared by every clone, the
/// loads that take it as an input reading it as they run. It settles once, with a value, or with none where its work
/// ended without answering or was never run.
pub struct LoadNode<T> {
  cell: Arc<LoadCell<T>>,
}

impl<T> LoadNode<T> {
  pub(crate) fn new(cell: Arc<LoadCell<T>>) -> Self {
    Self { cell }
  }

  /// What it reads, as logs name it.
  pub fn get_what(&self) -> &'static str {
    self.cell.get_what()
  }

  /// What it read, once it settled with a value; none before, and none where it ended without answering.
  pub fn get(&self) -> Option<&T> {
    self.cell.get()
  }

  /// Whether it has yet to settle.
  pub fn is_pending(&self) -> bool {
    !self.cell.is_settled()
  }

  /// What it read, moved out where this is its last handle; none where it settled with nothing. It hands itself back
  /// while another handle reads it, as its producer does for a moment after settling.
  ///
  /// # Errors
  ///
  /// Returns the node where another handle holds it.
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
