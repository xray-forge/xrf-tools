use xrf_renderer_contract::{RenderRect, RenderSceneId, RenderViewOptions};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::frame::view_id::ViewId;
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
