use std::time::Duration;

use xrf_renderer_contract::RenderFrameRate;
use xrf_renderer_core::ExecutedGroup;

use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Measured times of a frame as it is presented.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PresentedFrame<'f> {
  /// Tag that this frame's own GPU span is read back with later.
  pub tag: u64,
  /// Limit and vsync that paced it.
  pub frame_rate: RenderFrameRate,
  /// Render thread time from the start of drawing, without its waits.
  pub cpu: Duration,
  pub phases: FramePhases,
  /// GPU times of earlier frames read back since the last frame, oldest first.
  pub spans: &'f [FrameSpan],
  pub groups: &'f [ExecutedGroup],
}
