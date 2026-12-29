use crate::frame::readback::readback_copy::ReadbackCopy;
use crate::frame::view_id::ViewId;
use crate::thread::copies::readback::finished_frame_options::FinishedFrameOptions;
use crate::thread::copies::readback::readback_plane::ReadbackPlane;

/// Readback of a view's finished frame: the frame is presented apart from its window as `finished` asks and copied by
/// `picture`, and `plane` copies one of the view's own targets beside it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameReadback<'a> {
  pub view: ViewId,
  pub finished: FinishedFrameOptions,
  /// Name of the copy pass in the frame timings.
  pub copy_label: &'static str,
  pub picture: ReadbackCopy<'a>,
  pub plane: Option<ReadbackPlane<'a>>,
}
