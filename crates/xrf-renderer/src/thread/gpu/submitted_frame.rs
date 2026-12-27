use std::time::Duration;

use xrf_renderer_core::ExecutedGroup;

/// Frame submitted to the GPU.
pub(crate) struct SubmittedFrame {
  /// Executed encode groups of its graph.
  pub groups: Vec<ExecutedGroup>,
  /// Submission index, where the queue returned one.
  pub index: Option<wgpu::SubmissionIndex>,
  /// Time waited for its due submission under a frame rate limit.
  pub paced: Duration,
}
