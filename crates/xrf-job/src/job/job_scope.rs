use std::sync::Arc;

use crate::job::{JobState, ScopeState};

/// A scope of a job, entered until this is dropped.
pub struct JobScope {
  state: Arc<JobState>,
  scope: Arc<ScopeState>,
}

impl JobScope {
  pub(crate) fn new(state: Arc<JobState>, scope: Arc<ScopeState>) -> Self {
    Self { state, scope }
  }

  /// Count one unit of this scope as done.
  pub fn advance(&self) {
    self.advance_by(1);
  }

  /// Count `units` at once, for a scope whose steps are not all one unit — bytes written by a single copy, say.
  pub fn advance_by(&self, units: u64) {
    self.scope.advance_by(units);
    self.state.report_if_due();
  }

  /// Enter a scope inside this one.
  pub fn enter(&self, id: impl Into<String>, total: Option<u64>) -> Self {
    JobState::enter(&self.state, id, total)
  }

  /// How far this scope has got, which is what a caller reporting its own result asks for.
  pub fn get_completed(&self) -> u64 {
    self.scope.get_completed()
  }
}

impl Drop for JobScope {
  /// Leaves the scope. The scope it was entered in counts only what its own owner advances.
  fn drop(&mut self) {
    self.state.emit();
    self.state.leave(&self.scope);
  }
}
