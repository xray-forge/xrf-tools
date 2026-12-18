use xrf_renderer_contract::RenderViewportId;

use crate::capture::record::record_shot::RecordShot;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::view::view_id::ViewId;

/// A recording frame copied out of a viewport, awaiting readback.
pub(crate) struct RecordCopy {
  pub viewport: RenderViewportId,
  pub shot: RecordShot,
}

impl RecordCopy {
  /// Its readback: the viewport's frame at the recording's size, as a screenshot is, into the recording's buffer. Its
  /// two passes form the recording's span in the frame timings.
  pub(crate) fn get_readback(&self) -> FrameReadback<'_> {
    FrameReadback {
      view: ViewId::Own(self.viewport),
      finished: FinishedFrameOptions {
        label: "record frame",
        size: self.shot.get_size(),
        format: RecordShot::FORMAT,
        is_helped: false,
      },
      copy_label: "record frame copy",
      picture: self.shot.get_copy(),
      plane: None,
    }
  }
}
