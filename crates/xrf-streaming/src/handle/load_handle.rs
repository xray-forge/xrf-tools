use std::sync::Arc;

use crate::handle::load_handle_state::LoadHandleState;
use crate::handle::streaming_priority::StreamingPriority;

/// The owner's end of a set of loads, a level's or one loader's within it: it sets how soon they run against those of
/// other handles, and dropping it releases them. Loads go under it through the workers it makes
/// (`LoadWorkers::with_handle`), and a handle made from those (`LoadWorkers::create_handle`) sits within it, following
/// its priority until it sets its own, and released with it.
///
/// A release drops the handle's submitted loads (`LoadWorkers::submit`) still queued, or handed to the pool but not
/// started, unrun; they are their submitter's alone. A launched load (`LoadWorkers::launch`) runs whatever becomes of
/// its handle, since loads of other handles may read the node it settles.
pub struct LoadHandle {
  state: Arc<LoadHandleState>,
}

impl LoadHandle {
  pub(crate) fn new(state: Arc<LoadHandleState>) -> Self {
    Self { state }
  }

  pub(crate) fn get_state(&self) -> &Arc<LoadHandleState> {
    &self.state
  }

  /// Runs its loads, and those of handles within it that set none, at `priority` from the next load handed to the
  /// pool; the queue keys its loads again only when a priority changed.
  pub fn set_priority(&self, priority: StreamingPriority) {
    self.state.set_priority(priority);
  }

  /// Its priority, or that of the handle it sits within where it set none; the lowest once either is released.
  pub fn get_priority(&self) -> StreamingPriority {
    self.state.get_priority()
  }
}

impl Drop for LoadHandle {
  fn drop(&mut self) {
    self.state.release();
  }
}
