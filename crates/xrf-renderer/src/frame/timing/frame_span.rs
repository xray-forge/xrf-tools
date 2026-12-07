/// One frame's GPU time read back a few frames after it was drawn, by the tag it was begun under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameSpan {
  pub tag: u64,
  /// Milliseconds the GPU spent on the frame from its first command to its last.
  pub gpu: f32,
  /// Milliseconds from the frame's camera read to the GPU finishing its last command (render latency); none where the
  /// GPU's clock cannot be placed on the CPU's.
  pub render_latency: Option<f32>,
}
