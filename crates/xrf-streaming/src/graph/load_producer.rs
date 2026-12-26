use std::sync::Arc;

use crate::graph::load_cell::LoadCell;

/// Single writer of a load's cell, held by its queued work.
///
/// Dropping it unsettled settles the cell with nothing, as when a closing queue drops the work unrun.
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
