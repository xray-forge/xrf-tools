use xrf_renderer_core::ExecutedGroup;

/// A frame's work handed to the GPU: its graph's encode groups as executed, and the submission that carries it, none
/// where the queue answered none.
pub(crate) struct SubmittedFrame {
  pub groups: Vec<ExecutedGroup>,
  pub index: Option<wgpu::SubmissionIndex>,
}
