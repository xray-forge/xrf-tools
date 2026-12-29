use crate::frame::view_id::ViewId;
use crate::view::record::readied_frame::ReadiedFrame;
use crate::viewport::pick::drawn_pick::DrawnPick;

/// View frame ready for the frame graph, with its pick if it draws one.
pub(crate) struct ReadiedView {
  pub id: ViewId,
  pub frame: ReadiedFrame,
  pub pick: Option<DrawnPick>,
}
