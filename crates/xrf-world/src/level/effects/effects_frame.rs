use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderLightState, RenderPlacedLight};
use xrf_renderer_core::ProxyHandle;

use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::started_effect::StartedEffect;
use crate::level::effects::object_motion_pose::ObjectMotionPose;

/// Result of a frame of a level's effects besides its scene updates.
///
/// It holds the wind, how the changing lights are drawn, and the pose and speed of each object motion by name, in
/// engine space.
#[derive(Default)]
pub(crate) struct EffectsFrame {
  pub gust: AmbientGust,
  pub light_states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState>,
  pub motions: HashMap<String, ObjectMotionPose>,
  /// Smoothed hemi at the camera; `None` when the level has no estimator.
  pub camera_hemi: Option<f32>,
  /// Openness to the sky at the camera for the rain loop; `None` when the level has no estimator.
  pub open_sky: Option<f32>,
  /// Ambient effect started this frame.
  pub started_effect: Option<StartedEffect>,
}
