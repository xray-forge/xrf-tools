use xrf_renderer_contract::RenderViewportId;

use crate::frame::readback::frame_capture::{CaptureReply, FrameCapture};
use crate::frame::view_id::ViewId;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;

/// Capture or screenshot being read back from a viewport's frame, with the channel for its result.
pub(crate) struct CaptureCopy {
  pub viewport: RenderViewportId,
  pub capture: FrameCapture,
  pub reply: CaptureReply,
}

impl CaptureCopy {
  /// Returns a screenshot's readback, or `None` for a capture, which is copied from its window's image.
  ///
  /// A screenshot shows the viewport's whole frame as in its window, without overlays or the selection outline, and
  /// with helpers when requested.
  pub(crate) fn get_readback(&self) -> Option<FrameReadback<'_>> {
    self.capture.is_screenshot().then(|| FrameReadback {
      view: ViewId::Own(self.viewport),
      finished: FinishedFrameOptions {
        label: "screenshot",
        size: self.capture.get_size(),
        format: self.capture.get_format(),
        is_helped: self.capture.is_helped(),
      },
      copy_label: "screenshot copy",
      picture: self.capture.get_picture_copy(),
      plane: None,
    })
  }
}
