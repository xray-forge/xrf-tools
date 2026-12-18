use xrf_renderer_contract::RenderViewportId;

use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::thread::copies::readback::readback_plane::ReadbackPlane;
use crate::thread::copies::readback::readback_target::ReadbackTarget;
use crate::view::view_id::ViewId;

/// A sequence's frame copied out of a viewport's frame, on its way back.
pub(crate) struct SequenceCopy {
  pub viewport: RenderViewportId,
  pub shot: SequenceShot,
}

impl SequenceCopy {
  /// Its readback: the viewport's frame at its whole size, as a screenshot is, with the G-buffer's material target,
  /// whose alpha holds the G-buffer flags.
  pub(crate) fn get_readback(&self) -> FrameReadback<'_> {
    FrameReadback {
      view: ViewId::Own(self.viewport),
      finished: FinishedFrameOptions {
        label: "sequence frame",
        size: self.shot.get_picture().get_size(),
        format: self.shot.get_picture().get_format(),
        is_helped: false,
      },
      copy_label: "sequence frame copy",
      picture: self.shot.get_picture().get_picture_copy(),
      plane: Some(ReadbackPlane {
        target: ReadbackTarget::Material,
        copy: self.shot.get_flags_copy(),
      }),
    }
  }
}
