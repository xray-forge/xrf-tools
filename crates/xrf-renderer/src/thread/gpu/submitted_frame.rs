use xrf_renderer_core::ExecutedGroup;

/// Frame submitted to the GPU: its graph's executed encode groups, and its submission index where the queue returned
/// one.
pub(crate) struct SubmittedFrame {
  pub groups: Vec<ExecutedGroup>,
  pub index: Option<wgpu::SubmissionIndex>,
}
