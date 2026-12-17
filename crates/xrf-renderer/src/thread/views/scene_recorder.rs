use xrf_renderer_contract::RenderSceneId;

use crate::view::view_id::ViewId;

/// A scene this frame draws and the view recording its own work, the first of its views to ready a frame: the
/// lights' faces, offered under it and readied from its frame.
#[derive(Clone, Copy)]
pub(crate) struct SceneRecorder {
  pub scene: RenderSceneId,
  pub view: ViewId,
}
