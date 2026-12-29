use xrf_renderer_contract::RenderWind;

use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::scene::level::view_time::ViewTime;

/// Inputs of a view's water from its frame.
pub(crate) struct WaterFrame<'a> {
  pub targets: Option<&'a ViewTargets>,
  /// Whether the loaded scene has any water, in the frustum or not.
  pub has_water: bool,
  /// Screen tiles that the level's water in the frustum may touch, by its bounding spheres; empty when there is none.
  pub tiles: ScreenTiles,
  /// The weather's `water_intensity`.
  pub intensity: f32,
  pub wind: RenderWind,
  /// Density of the rain.
  pub rain: f32,
  pub time: ViewTime,
}
