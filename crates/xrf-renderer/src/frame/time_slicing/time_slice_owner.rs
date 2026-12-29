use crate::frame::view_id::ViewId;

/// Owner of offered jobs, whose offers can be withdrawn together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimeSliceOwner {
  /// The scenes' own work, offered as they take the world's posts.
  Scenes,
  /// A view's work, withdrawn when the view draws nothing this frame.
  View(ViewId),
}
