use xrf_renderer_contract::{CameraView, RenderFoliageSway};

use crate::frame::view_time::ViewTime;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::wetness::level_wetness::LevelWetness;
use crate::scene::static_scene::draw::static_sight::StaticSight;

/// Per-frame level state every unit preparing a view reads: clock, ambient wind, wetness, sight and camera sky
/// visibility.
///
/// The scene's stores (statics, grass, lights, particles, trace) stay on the scene, read by the units that draw them.
#[derive(Clone, Copy)]
pub struct LevelPrepare {
  /// Level time at this frame and at the view's last one.
  pub time: ViewTime,
  pub grass_sway: [RenderFoliageSway; 2],
  pub rain_gust: f32,
  pub wetness: LevelWetness,
  /// Parts of the scene with their own passes that the view may see; the passes of the rest are skipped.
  pub sight: StaticSight,
  /// Smoothed sky visibility of the driving camera, or `None` where it is not estimated.
  pub camera_sky_visibility: Option<f32>,
}

impl LevelPrepare {
  /// Collects the state for `view` from `scene`, with the frame drawn at `time`.
  pub fn of(scene: &LevelScene, view: &CameraView, time: ViewTime) -> Self {
    Self {
      time,
      grass_sway: scene.grass_sway,
      rain_gust: scene.rain_gust,
      wetness: scene.wetness,
      sight: scene.statics.get_sight(&view.get_frustum()),
      camera_sky_visibility: scene.camera_sky_visibility,
    }
  }
}
