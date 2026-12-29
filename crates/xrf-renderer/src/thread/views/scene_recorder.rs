use xrf_renderer_contract::RenderSceneId;

use crate::frame::view_id::ViewId;

/// Scene drawn this frame and the view that records its own work, its light faces; this is the scene's first view with
/// a ready frame.
#[derive(Clone, Copy)]
pub(crate) struct SceneRecorder {
  pub scene: RenderSceneId,
  pub view: ViewId,
}
