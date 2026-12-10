use xrf_math::glam::{Vec2, Vec3, Vec3Swizzles};
use xrf_renderer_contract::{CameraFrame, RenderGrassBender};

use crate::contract::settings::world_grass_settings::WorldGrassSettings;
use crate::level::grass::view_cone::ViewCone;

/// What picks a frame's grass benders: the settings, where the camera stands over the ground and what it sees.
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

  /// How many slots may bend, from one up to the grass draw's limit.
  pub(crate) fn get_limit(&self) -> usize {
    (self.settings.benders as usize).clamp(1, RenderGrassBender::LIMIT)
  }

  /// Whether `position` is within the settings' distance of the camera over the ground.
  pub(crate) fn is_near(&self, position: Vec3) -> bool {
    position.xz().distance_squared(self.eye) <= self.settings.distance * self.settings.distance
  }

  /// Whether any of a sphere at `centre` of `radius` metres is in view.
  pub(crate) fn is_seen(&self, centre: Vec3, radius: f32) -> bool {
    self.cone.reaches(centre, radius)
  }
}
