use std::time::Instant;

use xrf_collections::HashMap;

use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::host::world::feedback::render_scene_feedback::RenderSceneFeedback;
use crate::host::world::render_scene_frame::RenderSceneFrame;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::host::world::render_world::RenderWorld;
use crate::host::world::view::render_view_frame::RenderViewFrame;
use crate::host::world::view::render_view_input::RenderViewInput;

/// A world no frame is drawn of: a thread whose only viewport is hidden handles its commands without one.
pub(crate) struct UndrawnWorld;

impl RenderWorld for UndrawnWorld {
  fn get_asked_scene(&self, _: RenderViewportId) -> Option<RenderSceneId> {
    None
  }

  fn advance_view(&mut self, _: RenderViewportId, _: RenderViewInput<'_>) -> RenderViewFrame {
    panic!("A test thread handling commands draws no frame");
  }

  fn advance_scenes(
    &mut self,
    _: Instant,
    _: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame> {
    panic!("A test thread handling commands draws no frame");
  }

  fn restart_scenes(&mut self) {}
}
