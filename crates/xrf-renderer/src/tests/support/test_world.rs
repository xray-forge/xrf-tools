use std::time::Instant;

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewportId, RenderWorld,
};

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
