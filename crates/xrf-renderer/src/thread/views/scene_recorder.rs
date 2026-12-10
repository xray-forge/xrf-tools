use xrf_renderer_contract::{RenderSceneId, RenderViewportId};

/// A scene this frame draws and the viewport recording its own work, the first of its views to ready a frame: the
/// lights' faces, offered under it and readied from its frame.
#[derive(Clone, Copy)]
pub(crate) struct SceneRecorder {
  pub scene: RenderSceneId,
  pub viewport: RenderViewportId,
}
