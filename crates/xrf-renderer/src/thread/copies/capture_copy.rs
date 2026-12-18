use xrf_renderer_contract::RenderViewportId;

use crate::frame::readback::frame_capture::{CaptureReply, FrameCapture};
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::view::view_id::ViewId;

/// A capture or screenshot copied out of a viewport's frame, on its way back, and where its answer goes.
pub(crate) struct CaptureCopy {
  pub viewport: RenderViewportId,
  pub capture: FrameCapture,
  pub reply: CaptureReply,
}

impl CaptureCopy {
  /// A screenshot's readback: the viewport's frame at its whole size, as its window shows it but without its overlays
  /// or its selection's outline, its helpers drawn over it where it asks. None for a capture, which is copied out of
  /// its window's image.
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
