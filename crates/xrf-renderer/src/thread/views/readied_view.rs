use crate::view::record::readied_frame::ReadiedFrame;
use crate::view::view_id::ViewId;
use crate::viewport::pick::drawn_pick::DrawnPick;

/// A view's frame readied for the frame's graph, with the pick it draws, where it draws one.
pub(crate) struct ReadiedView {
  pub id: ViewId,
  pub frame: ReadiedFrame,
  pub pick: Option<DrawnPick>,
}
