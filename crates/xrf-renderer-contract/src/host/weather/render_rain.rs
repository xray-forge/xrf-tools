use crate::host::weather::render_weather_model::RenderWeatherModel;

/// Assets of rain, as `dxRainRender` loads them: the streaks' texture and the splash's model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderRain {
  pub streak: String,
  /// Splash model, or `None` when it is missing, which draws no splashes.
  pub drop: Option<RenderWeatherModel>,
}
