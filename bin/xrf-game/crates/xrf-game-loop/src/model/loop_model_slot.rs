use std::sync::{Arc, Mutex, PoisonError};

use crate::model::loop_model::LoopModel;

/// Latest model of one subscription, which the loop thread writes and the subscriber reads. The lock is held only to
/// swap or clone one handle.
#[derive(Debug)]
pub(crate) struct LoopModelSlot<M> {
  latest: Mutex<Option<Arc<LoopModel<M>>>>,
}

impl<M> LoopModelSlot<M> {
  /// Creates a slot holding no model yet.
  pub(crate) fn new() -> Self {
    Self {
      latest: Mutex::new(None),
    }
  }

  /// Returns the latest model; `None` until the loop took the subscription.
  pub(crate) fn get_latest(&self) -> Option<Arc<LoopModel<M>>> {
    self.latest.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Puts `model` in place of the latest.
  pub(crate) fn publish(&self, model: LoopModel<M>) {
    *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(model));
  }
}
