use xrf_renderer_contract::{RenderRect, RenderSceneId, RenderViewOptions, RenderViewportId};

use crate::scene::level::scene_asks::SceneAsks;
use crate::thread::views::readied_view::ReadiedView;

/// A viewport's view of a scene readied this frame, waiting for its scene to settle every view's asks: the scene, what
/// it asked of it, the options and the rectangle its frame was prepared with, which it finishes with, and its graph's
/// frame, none where it readied none.
pub(crate) struct PreparedView {
  pub id: RenderViewportId,
  pub scene: RenderSceneId,
  pub asks: SceneAsks,
  pub options: RenderViewOptions,
  pub output: RenderRect,
  /// Device pixels per CSS pixel of the viewport's layout, which the overlays are sized by.
  pub scale: f32,
  pub frame: Option<ReadiedView>,
}
