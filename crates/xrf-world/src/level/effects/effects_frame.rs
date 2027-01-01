use xrf_collections::HashMap;
use xrf_renderer_contract::{AmbientGust, RenderMotionPose};
use xrf_visual::LightGroupId;

use crate::level::ambient::started_effect::StartedEffect;

/// Result of a frame of a level's effects besides its scene updates.
///
/// It holds the wind, the visible share of each light group, and the pose and speed of each object motion by name, in
/// engine space.
#[derive(Default)]
pub(crate) struct EffectsFrame {
  pub gust: AmbientGust,
  pub light_shares: HashMap<LightGroupId, f32>,
  pub motions: HashMap<String, RenderMotionPose>,
  /// Smoothed hemi at the camera; `None` when the level has no estimator.
  pub camera_hemi: Option<f32>,
  /// Openness to the sky at the camera for the rain loop; `None` when the level has no estimator.
  pub open_sky: Option<f32>,
  /// Ambient effect started this frame.
  pub started_effect: Option<StartedEffect>,
}
