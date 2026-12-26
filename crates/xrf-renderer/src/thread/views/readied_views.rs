use crate::thread::views::readied_view::ReadiedView;
use crate::thread::views::scene_recorder::SceneRecorder;

/// Frames readied this frame, and the view that records each scene's own work.
pub(crate) struct ReadiedViews {
  pub frames: Vec<ReadiedView>,
  pub recorders: Vec<SceneRecorder>,
}
