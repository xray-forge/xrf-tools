/// GPU time of one frame, read back a few frames later and identified by its tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameSpan {
  pub tag: u64,
  /// GPU milliseconds from the frame's first command to its last.
  pub gpu: f32,
  /// Milliseconds from the frame's camera read to the end of its GPU work, or of the hold that shows it at an even
  /// time; `None` when the GPU clock cannot be calibrated to the CPU's.
  pub render_latency: Option<f32>,
}
