use std::time::{Duration, Instant};

/// Submission of one frame's work to the GPU and its time.
#[derive(Clone, Debug)]
pub(crate) struct SubmittedFrameTime {
  pub index: wgpu::SubmissionIndex,
  /// When the submission returned.
  pub at: Instant,
  /// Time the submission itself took.
  pub took: Duration,
}
