use xrf_math::glam::{Vec2, Vec3, Vec3Swizzles};
use xrf_renderer_contract::{CameraFrame, RenderGrassBender};

use crate::contract::settings::world_grass_settings::WorldGrassSettings;
use crate::level::grass::view_cone::ViewCone;

/// Inputs that select a frame's grass benders: the settings, and the camera's position and view.
pub(crate) struct GrassView<'a> {
  pub settings: &'a WorldGrassSettings,
  eye: Vec2,
  cone: ViewCone,
}

impl<'a> GrassView<'a> {
  pub(crate) fn new(settings: &'a WorldGrassSettings, camera: &CameraFrame) -> Self {
    Self {
      settings,
      eye: camera.position.xz(),
      cone: ViewCone::of(camera),
    }
  }

  /// Returns the number of usable slots, from one to the grass draw's limit.
  pub(crate) fn get_limit(&self) -> usize {
    (self.settings.benders as usize).clamp(1, RenderGrassBender::LIMIT)
  }

  /// Returns whether `position` is within the settings' ground distance of the camera.
  pub(crate) fn is_near(&self, position: Vec3) -> bool {
    position.xz().distance_squared(self.eye) <= self.settings.distance * self.settings.distance
  }

  /// Returns whether any part of a sphere is in view; `radius` is in metres.
  pub(crate) fn is_seen(&self, centre: Vec3, radius: f32) -> bool {
    self.cone.reaches(centre, radius)
  }
}
