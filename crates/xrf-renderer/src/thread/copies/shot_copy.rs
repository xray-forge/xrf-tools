use xrf_renderer_contract::RenderViewportId;

use crate::frame::readback::frame_capture::FrameCapture;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::thread::copies::readback::readback_plane::ReadbackPlane;
use crate::thread::copies::readback::readback_target::ReadbackTarget;
use crate::view::view_id::ViewId;

/// A shot copied out of the frame a viewport's capture drew, on its way back.
pub(crate) struct ShotCopy {
  pub viewport: RenderViewportId,
  pub capture: FrameCapture,
}

impl ShotCopy {
  /// Its readback: the frame its capture drew at the shot's drawn size, with its depth, which a map tile's coverage is
  /// read from.
  pub(crate) fn get_readback(&self) -> FrameReadback<'_> {
    FrameReadback {
      view: ViewId::Capture(self.viewport),
      finished: FinishedFrameOptions {
        label: "capture shot",
        size: self.capture.get_size(),
        format: self.capture.get_format(),
        is_helped: false,
      },
      copy_label: "capture shot copy",
      picture: self.capture.get_picture_copy(),
      plane: self.capture.get_coverage_copy().map(|copy| ReadbackPlane {
        target: ReadbackTarget::Depth,
        copy,
      }),
    }
  }
}
