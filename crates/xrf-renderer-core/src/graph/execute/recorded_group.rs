use crate::graph::execute::executed_group::ExecutedGroup;

/// One encode group as recorded: its command buffers in submit order, what its encoding took, and what wgpu refused of
/// it.
pub(crate) struct RecordedGroup {
  pub commands: Vec<wgpu::CommandBuffer>,
  pub executed: ExecutedGroup,
  pub error: Option<wgpu::Error>,
}

impl RecordedGroup {
  /// What wgpu refused of it, said for an error; `None` where it refused nothing.
  pub(crate) fn describe_error(&self) -> Option<String> {
    self
      .error
      .as_ref()
      .map(|error| format!("group '{}': {error}", self.executed.name))
  }
}
