use crate::contract::viewport::render_viewport_id::RenderViewportId;

/// Who offers a time-sliced job, which a withdrawal takes back together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimeSliceOwner {
  /// The scenes' own work, offered as they take in what the world posted, apart from any view.
  Scenes,
  /// A view's work, withdrawn when it draws nothing this frame.
  View(RenderViewportId),
}
