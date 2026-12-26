use std::sync::Arc;

use crate::handle::load_handle_state::LoadHandleState;
use crate::handle::streaming_priority::StreamingPriority;

/// Owner of a set of loads, such as a level's: it sets their priority against other handles, and dropping it releases
/// them.
///
/// Loads go under it through `LoadWorkers::with_handle`. A handle created from those workers is nested in it: it
/// follows this priority until it sets its own, and is released with it.
///
/// A release drops submitted loads (`LoadWorkers::submit`) that have not started. Launched loads
/// (`LoadWorkers::launch`) still run, since loads of other handles may read their nodes.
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

  /// Sets the priority of its loads, and of nested handles that set none, from the next load handed to the pool.
  pub fn set_priority(&self, priority: StreamingPriority) {
    self.state.set_priority(priority);
  }

  /// Returns its priority, or its parent's when it set none; `Lowest` once either is released.
  pub fn get_priority(&self) -> StreamingPriority {
    self.state.get_priority()
  }
}

impl Drop for LoadHandle {
  fn drop(&mut self) {
    self.state.release();
  }
}
