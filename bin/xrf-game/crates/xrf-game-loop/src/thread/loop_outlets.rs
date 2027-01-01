use std::sync::Arc;
use std::task::Waker;

use crate::snapshot::loop_events::LoopEvents;
use crate::snapshot::loop_snapshots::LoopSnapshots;
use crate::state::loop_state::LoopState;

/// Loop thread outputs: frames and status, events, and the waker.
pub(crate) struct LoopOutlets<S: LoopState> {
  pub snapshots: Arc<LoopSnapshots<S::Frame>>,
  pub events: Arc<LoopEvents<S::Event>>,
  pub waker: Option<Waker>,
}

impl<S: LoopState> LoopOutlets<S> {
  /// Wakes the session's reader, if any.
  pub(crate) fn wake(&self) {
    if let Some(waker) = &self.waker {
      waker.wake_by_ref();
    }
  }
}

impl<S: LoopState> Clone for LoopOutlets<S> {
  fn clone(&self) -> Self {
    Self {
      snapshots: Arc::clone(&self.snapshots),
      events: Arc::clone(&self.events),
      waker: self.waker.clone(),
    }
  }
}
