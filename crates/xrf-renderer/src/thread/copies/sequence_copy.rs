use xrf_renderer_contract::RenderViewportId;

use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::frame::view_id::ViewId;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::thread::copies::readback::readback_plane::ReadbackPlane;
use crate::thread::copies::readback::readback_target::ReadbackTarget;

/// Sequence frame copied out of a viewport, awaiting readback.
pub(crate) struct SequenceCopy {
  pub viewport: RenderViewportId,
  pub shot: SequenceShot,
}

impl SequenceCopy {
  /// Returns the readback of the viewport's whole frame, with the G-buffer's material target for its flags.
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
