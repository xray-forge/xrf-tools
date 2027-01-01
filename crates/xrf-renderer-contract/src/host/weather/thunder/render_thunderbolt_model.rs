use xrf_material::MaterialBlend;

use crate::host::weather::render_weather_model::RenderWeatherModel;

/// Model of a bolt: its mesh in engine space, one unit long from the top down, and its blend.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderThunderboltModel {
  pub mesh: RenderWeatherModel,
  /// How it is laid over the scene; its cutoff is not read.
  pub blend: MaterialBlend,
}
