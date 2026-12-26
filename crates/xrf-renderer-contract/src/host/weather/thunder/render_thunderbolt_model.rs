use xrf_material::XraySurfaceDraw;

use crate::host::weather::render_weather_model::RenderWeatherModel;

/// `lightning_model` of a bolt: its mesh in engine space, one unit long from the top down, and the compositing of its
/// shader.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderboltModel {
  pub mesh: RenderWeatherModel,
  pub draw: XraySurfaceDraw,
}
