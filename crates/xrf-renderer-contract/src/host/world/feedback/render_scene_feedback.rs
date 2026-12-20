use xrf_renderer_core::ProxyHandle;

use crate::host::level::particles::placed_effect::PlacedEffect;
use crate::host::world::feedback::render_model_failure::RenderModelFailure;
use crate::host::world::feedback::render_sector_failure::RenderSectorFailure;
use crate::host::world::handle::render_emitter::RenderEmitter;

/// A scene's report to the world since the last: failed sectors and models, finished effects, readiness, and whether its
/// skeletons are drawn.
#[derive(Default)]
pub struct RenderSceneFeedback {
  pub sector_failures: Vec<RenderSectorFailure>,
  pub model_failures: Vec<RenderModelFailure>,
  pub finished_effects: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  /// Whether everything the level opens with has been resident at least once since its scene was made.
  pub has_been_ready: bool,
  /// Whether the renderer let the released scene go to keep its streaming pools, so the world drops it.
  pub is_evicted: bool,
  /// Whether a viewport showing it or asking for it draws its skeletons this frame, which alone need their segments
  /// (`RenderSceneFrame::skeleton_segments`).
  pub is_skeleton_drawn: bool,
}
