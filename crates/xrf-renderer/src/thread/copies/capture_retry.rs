use xrf_renderer_contract::RenderViewportId;

use crate::frame::readback::frame_capture::CaptureReply;

/// Capture whose window gave no image this frame, returned to its viewport for the next presented frame.
pub(crate) struct CaptureRetry {
  pub viewport: RenderViewportId,
  pub reply: CaptureReply,
}
