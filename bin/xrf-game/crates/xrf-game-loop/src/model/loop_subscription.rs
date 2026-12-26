use std::sync::{Arc, Weak};

use crate::loop_stepper::LoopStepper;
use crate::model::loop_model::LoopModel;
use crate::model::loop_model_read::LoopModelRead;
use crate::model::loop_model_slot::LoopModelSlot;
use crate::state::loop_state::LoopState;
use crate::thread::loop_control::LoopModelRefresh;

/// Handle to a model the loop keeps fresh ([`crate::GameLoop::subscribe`]).
///
/// Dropping it unsubscribes: the loop holds only a weak reference and discards the read at its next refresh.
#[derive(Debug)]
pub struct LoopSubscription<M> {
  slot: Arc<LoopModelSlot<M>>,
}

/// Inputs a model was built from: the count of state replacements and the read's key.
#[derive(PartialEq, Eq)]
struct LoopModelSource<K> {
  replacements: u64,
  key: K,
}

impl<M: Send + Sync + 'static> LoopSubscription<M> {
  /// Creates a subscription without a model.
  pub(crate) fn new() -> Self {
    Self {
      slot: Arc::new(LoopModelSlot::new()),
    }
  }

  /// Returns the latest model; `None` until the loop takes the subscription, which a held loop does too.
  pub fn get_latest(&self) -> Option<Arc<LoopModel<M>>> {
    self.slot.get_latest()
  }

  /// Creates the refresh the loop thread runs to keep this subscription's model fresh with `read`.
  ///
  /// It returns `false` without reading once the handle is dropped. Otherwise it builds and publishes only when the
  /// read's key or the stepper's count of replacements changed.
  pub(crate) fn create_refresh<S, R>(&self, read: R) -> LoopModelRefresh<S>
  where
    S: LoopState,
    R: LoopModelRead<S, Model = M>,
  {
    let slot: Weak<LoopModelSlot<M>> = Arc::downgrade(&self.slot);
    let mut built: Option<LoopModelSource<R::Key>> = None;

    Box::new(move |stepper: &LoopStepper<S>| {
      let Some(slot) = slot.upgrade() else {
        return false;
      };
      let state: &S = stepper.get_state();
      let source: LoopModelSource<R::Key> = LoopModelSource {
        replacements: stepper.get_replacements(),
        key: read.find_key(state),
      };

      if built.as_ref() != Some(&source) {
        slot.publish(LoopModel {
          tick: stepper.get_time().tick,
          model: read.build(state),
        });
        built = Some(source);
      }

      true
    })
  }
}
