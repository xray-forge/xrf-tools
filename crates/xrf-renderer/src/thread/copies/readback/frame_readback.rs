use crate::frame::readback::readback_copy::ReadbackCopy;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::readback_plane::ReadbackPlane;
use crate::view::view_id::ViewId;

/// What a frame copies back of a view's finished frame: the frame presented apart from its window as `finished` asks,
/// copied whole by `picture`, and one of the view's own targets copied by `plane` beside it. A screenshot, a capture's
/// shot, a sequence's frame and a recording's frame are each one, declared alike.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameReadback<'a> {
  pub view: ViewId,
  pub finished: FinishedFrameOptions,
  /// The copy pass's name, which the frame timings list.
  pub copy_label: &'static str,
  pub picture: ReadbackCopy<'a>,
  pub plane: Option<ReadbackPlane<'a>>,
}
