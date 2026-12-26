use std::time::Duration;

use crate::graph::execute::executed_group::ExecutedGroup;

/// Recorded frame graph: the command buffers in order for one submit, and the CPU cost of each encode group.
pub struct ExecutedGraph {
  pub commands: Vec<wgpu::CommandBuffer>,
  pub groups: Vec<ExecutedGroup>,
  /// Time the executing thread waited for all groups to record; less than their sum, since they record in parallel.
  pub encode: Duration,
}
