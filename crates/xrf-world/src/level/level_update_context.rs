use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraFrame, RenderViewOptions, RenderViewportId};

use crate::contract::settings::world_settings::WorldSettings;
use crate::contract::world_toggles::WorldToggles;
use crate::level::ambient::ambient_frame::AmbientFrame;

/// What the world and the viewport driving a level's scene give the level's frame: the world's settings, which viewport
/// it is, its view's options and toggles, the ambients its weather plays, none while nothing plays, where its camera
/// stands, in engine space, and its camera's frame, which first-person sockets show through.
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
