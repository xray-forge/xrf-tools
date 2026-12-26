use crate::graph::execute::executed_group::ExecutedGroup;

/// Recorded encode group: its command buffers in submit order, its CPU cost, and any wgpu error.
pub(crate) struct RecordedGroup {
  pub commands: Vec<wgpu::CommandBuffer>,
  pub executed: ExecutedGroup,
  pub error: Option<wgpu::Error>,
}

impl RecordedGroup {
  /// Returns the wgpu error with the group's name, or `None` when there was none.
  pub(crate) fn describe_error(&self) -> Option<String> {
    self
      .error
      .as_ref()
      .map(|error| format!("group '{}': {error}", self.executed.name))
  }
}
