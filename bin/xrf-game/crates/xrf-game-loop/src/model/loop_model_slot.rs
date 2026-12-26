use std::sync::{Arc, Mutex, PoisonError};

use crate::model::loop_model::LoopModel;

/// Latest model of one subscription, written by the loop thread and read by the subscriber.
///
/// The lock is held only to swap or clone one handle.
#[derive(Debug)]
pub(crate) struct LoopModelSlot<M> {
  latest: Mutex<Option<Arc<LoopModel<M>>>>,
}

impl<M> LoopModelSlot<M> {
  /// Creates a slot without a model.
  pub(crate) fn new() -> Self {
    Self {
      latest: Mutex::new(None),
    }
  }

  /// Returns the latest model; `None` until the loop takes the subscription.
  pub(crate) fn get_latest(&self) -> Option<Arc<LoopModel<M>>> {
    self.latest.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Replaces the latest model with `model`.
  pub(crate) fn publish(&self, model: LoopModel<M>) {
    *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(model));
  }
}
