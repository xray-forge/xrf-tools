use crate::frame::readback::frame_capture::{CaptureReply, FrameCapture};

/// Capture or screenshot copied from a viewport's frame, awaiting readback, with the channel for its result.
pub(crate) struct CaptureInFlight {
  pub capture: FrameCapture,
  pub reply: CaptureReply,
}
