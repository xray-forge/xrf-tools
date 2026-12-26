use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraFrame, RenderViewOptions, RenderViewportId};

use crate::contract::settings::world_settings::WorldSettings;
use crate::contract::world_toggles::WorldToggles;
use crate::level::ambient::ambient_frame::AmbientFrame;

/// Inputs of a level's frame from the world and the driving viewport.
///
/// `ambient` is `None` while no weather plays, `eye` is in engine space, and first-person sockets are seen through
/// `camera`.
#[derive(Clone, Copy)]
pub(crate) struct LevelUpdateContext<'a> {
  pub viewport: RenderViewportId,
  pub settings: &'a WorldSettings,
  pub options: &'a RenderViewOptions,
  pub toggles: &'a WorldToggles,
  pub ambient: Option<AmbientFrame<'a>>,
  pub eye: Vec3,
  pub camera: CameraFrame,
  /// Whether the driving viewport's host covers its picture (`WorldViewport::is_covered`).
  pub is_covered: bool,
}
