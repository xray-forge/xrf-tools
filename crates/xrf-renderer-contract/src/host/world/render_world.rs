use std::time::Instant;

use xrf_collections::HashMap;

use crate::host::world::feedback::render_scene_feedback::RenderSceneFeedback;
use crate::host::world::render_scene_frame::RenderSceneFrame;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::host::world::view::render_view_frame::RenderViewFrame;
use crate::host::world::view::render_view_input::RenderViewInput;
use crate::viewport::render_viewport_id::RenderViewportId;

/// World that a renderer draws, run on the render thread before each frame.
///
/// It advances its simulation and returns each viewport's camera and environment, then each scene's changes.
pub trait RenderWorld: Send {
  /// Returns the scene a viewport currently requests, or `None`; the viewport's next frame shows it.
  fn get_asked_scene(&self, viewport: RenderViewportId) -> Option<RenderSceneId>;

  /// Advances a viewport's camera and weather by a frame and returns what the viewport draws.
  fn advance_view(&mut self, viewport: RenderViewportId, input: RenderViewInput<'_>) -> RenderViewFrame;

  /// Advances every scene to `now`, after all viewports: streams it, poses it and plays its effects for its driving
  /// viewport.
  ///
  /// `feedback` holds each scene's report of the last frame, also for a requested scene that does not exist yet. A
  /// scene missing from the result is gone.
  fn advance_scenes(
    &mut self,
    now: Instant,
    feedback: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame>;

  /// Streams every scene in again from the start, after the renderer lost its GPU and everything on it.
  fn restart_scenes(&mut self);
}
