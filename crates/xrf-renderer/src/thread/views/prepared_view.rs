use xrf_renderer_contract::{RenderRect, RenderSceneId, RenderViewOptions};
use xrf_renderer_features::LightAsks;
use xrf_renderer_scene::ViewId;

use crate::thread::views::readied_view::ReadiedView;

/// View prepared this frame that waits for its scene to settle the requests of all views.
///
/// It holds the scene, the view's requests, the options and rectangle to finish with, and the graph frame if one was
/// readied.
pub(crate) struct PreparedView {
  pub id: ViewId,
  pub scene: RenderSceneId,
  pub asks: LightAsks,
  pub options: RenderViewOptions,
  pub output: RenderRect,
  /// Device pixels per CSS pixel of the viewport's layout, which scales the overlays.
  pub scale: f32,
  pub frame: Option<ReadiedView>,
}
