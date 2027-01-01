use xray_spawn::SpawnId;
use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::RenderMotionPose;

use crate::level::effects::level_campfires::LevelCampfires;

/// What the lights of a level follow in a frame.
pub(crate) struct LightConditions<'a> {
  pub campfires: &'a mut LevelCampfires,
  /// Zones in slow mode.
  pub slow_zones: &'a HashSet<SpawnId>,
  /// Poses of the object motions by name, in engine space.
  pub motions: &'a HashMap<String, RenderMotionPose>,
  /// Whether the artefacts that only a detector reveals are shown.
  pub is_detector_hidden_lit: bool,
}
