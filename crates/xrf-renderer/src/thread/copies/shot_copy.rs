use xrf_renderer_contract::RenderViewportId;

use crate::frame::readback::frame_capture::FrameCapture;

/// A shot copied out of the frame a viewport's capture drew, on its way back.
pub(crate) struct ShotCopy {
  pub viewport: RenderViewportId,
  pub capture: FrameCapture,
}
