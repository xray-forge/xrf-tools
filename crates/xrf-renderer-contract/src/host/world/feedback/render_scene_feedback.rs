use xrf_renderer_core::ProxyHandle;

use crate::host::level::particles::placed_effect::PlacedEffect;
use crate::host::world::feedback::render_model_failure::RenderModelFailure;
use crate::host::world::feedback::render_sector_failure::RenderSectorFailure;
use crate::host::world::handle::render_emitter::RenderEmitter;
use crate::host::world::handle::render_model::RenderModel;

/// Report from a scene to the world, covering the time since the last one.
#[derive(Default)]
pub struct RenderSceneFeedback {
  pub sector_failures: Vec<RenderSectorFailure>,
  pub model_failures: Vec<RenderModelFailure>,
  /// Models whose every texture was uploaded or failed, each reported once, so an object of one is drawn whole from its
  /// first frame.
  pub settled_models: Vec<ProxyHandle<RenderModel>>,
  pub finished_effects: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  /// Whether everything the level opens with has been resident at least once since the scene was created.
  pub has_been_ready: bool,
  /// Whether the renderer evicted the released scene to free its memory, so the world must drop it.
  pub is_evicted: bool,
  /// Whether a viewport draws the scene's skeletons this frame, which needs `RenderSceneFrame::skeleton_segments`.
  pub is_skeleton_drawn: bool,
}
