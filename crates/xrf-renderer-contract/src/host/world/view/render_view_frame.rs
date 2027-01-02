use std::sync::Arc;

use crate::camera::camera_frame::CameraFrame;
use crate::host::weather::render_level_weather::RenderLevelWeather;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::lighting::weather::render_sky::RenderSky;

/// State that the world gives a viewport for a frame.
#[derive(Default)]
pub struct RenderViewFrame {
  /// Scene the viewport shows, or `None` for an empty one.
  pub scene: Option<RenderSceneId>,
  pub camera: CameraFrame,
  pub lighting: RenderLighting,
  /// Sky that an asset viewer's surfaces reflect, whatever the world's weather.
  pub asset_sky: Arc<RenderSky>,
  /// Number of times the lighting changed at once instead of blending, as when a clock or weather is forced.
  ///
  /// A reader compares it with the count it last saw, so it misses no change when it skips frames.
  pub lighting_cuts: u64,
  /// Weather assets that belong to the lighting: rain, bolts and models.
  pub weather: Option<Arc<RenderLevelWeather>>,
  /// Game seconds that pass on the weather's clock in a real second.
  pub clock_rate: f32,
}
