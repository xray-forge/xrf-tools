use std::time::Duration;

use crate::graph::execute::executed_group::ExecutedGroup;

/// A frame graph recorded: each encode group's command buffers and those its passes handed over, in order for one
/// submit, and what each group cost the CPU.
pub struct ExecutedGraph {
  pub commands: Vec<wgpu::CommandBuffer>,
  pub groups: Vec<ExecutedGroup>,
  /// What recording the groups cost the thread that executed the graph, from the first's start to the last's end: less
  /// than their sum, since they record in parallel.
  pub encode: Duration,
}
