use xrf_renderer_contract::RenderScreenshot;

use crate::frame::readback::frame_capture::CaptureReply;

/// Screenshot requested of a viewport and waiting for a frame, with its options and the channel for its result.
pub(crate) struct PendingScreenshot {
  pub screenshot: RenderScreenshot,
  pub reply: CaptureReply,
}
