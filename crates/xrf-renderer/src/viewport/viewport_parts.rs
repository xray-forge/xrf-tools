use xrf_renderer_contract::{RenderSceneId, RenderSelection, RenderViewFrame, RenderViewOptions};

use crate::capture::capture_job::CaptureJob;
use crate::pass::view::view_binding::ViewBinding;
use crate::view::scene_view::SceneView;
use crate::viewport::viewport_overlays::ViewportOverlays;

/// Viewport split for readying its frame (`RenderViewport::split`): read-only inputs, and the view, camera binding and
/// capture that readying writes.
pub(crate) struct ViewportParts<'a> {
  pub options: &'a RenderViewOptions,
  /// World's answer for this frame.
  pub world: &'a RenderViewFrame,
  pub overlays: &'a ViewportOverlays,
  pub selection: Option<&'a RenderSelection>,
  /// Scene shown and the viewport's own view of it; `None` when none is shown.
  pub scene: Option<RenderSceneId>,
  pub view: Option<&'a mut SceneView>,
  /// Camera's GPU binding, created by the first frame that needs it.
  pub binding: &'a mut Option<ViewBinding>,
  /// Running capture drawn beside the viewport's own frames.
  pub capture: Option<&'a mut CaptureJob>,
}
