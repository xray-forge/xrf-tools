use std::sync::Arc;

use crate::job::{JobState, ScopeState};

/// Entered scope of a job, left on drop.
pub struct JobScope {
  state: Arc<JobState>,
  scope: Arc<ScopeState>,
}

impl JobScope {
  pub(crate) fn new(state: Arc<JobState>, scope: Arc<ScopeState>) -> Self {
    Self { state, scope }
  }

  /// Counts one unit as done.
  pub fn advance(&self) {
    self.advance_by(1);
  }

  /// Counts `units` as done at once, such as the bytes of a single copy.
  pub fn advance_by(&self, units: u64) {
    self.scope.advance_by(units);
    self.state.report_if_due();
  }

  /// Enters a scope inside this one.
  pub fn enter(&self, id: impl Into<String>, total: Option<u64>) -> Self {
    JobState::enter(&self.state, id, total)
  }

  /// Returns the number of units done.
  pub fn get_completed(&self) -> u64 {
    self.scope.get_completed()
  }
}

impl Drop for JobScope {
  /// Reports the final count and leaves the scope, adding nothing to its parent's count.
  fn drop(&mut self) {
    self.state.emit();
    self.state.leave(&self.scope);
  }
}
