use xrf_renderer_contract::RenderWind;
use xrf_renderer_scene::{ScreenTiles, ViewTargets, ViewTime};

/// Inputs of a view's water from its frame.
pub struct WaterFrame<'a> {
  pub targets: Option<&'a ViewTargets>,
  /// Whether the loaded scene has any water, in the frustum or not.
  pub has_water: bool,
  /// Screen tiles that the level's water in the frustum may touch, by its bounding spheres; empty when there is none.
  pub tiles: ScreenTiles,
  /// Brightness of the water by the weather.
  pub intensity: f32,
  pub wind: RenderWind,
  /// Density of the rain.
  pub rain: f32,
  pub time: ViewTime,
}
