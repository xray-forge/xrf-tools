use std::sync::Arc;

use crate::loading::graph::load_cell::LoadCell;

/// The one end that settles a load's cell, held by its queued work: settled with what the work read, or with nothing
/// where the work is dropped unrun, as the queue lets go of it on closing, or ends without answering.
pub(crate) struct LoadProducer<T> {
  cell: Option<Arc<LoadCell<T>>>,
}

impl<T> LoadProducer<T> {
  pub(crate) fn new(cell: Arc<LoadCell<T>>) -> Self {
    Self { cell: Some(cell) }
  }

  pub(crate) fn settle(mut self, value: T) {
    if let Some(cell) = self.cell.take() {
      cell.settle(Some(value));
    }
  }
}

impl<T> Drop for LoadProducer<T> {
  fn drop(&mut self) {
    if let Some(cell) = self.cell.take() {
      cell.settle(None);
    }
  }
}
