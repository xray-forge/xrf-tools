use xrf_renderer_contract::RenderRefractiveWaterSettings;

use crate::feature::weather::water::refractive::water_weather::WaterWeather;
use crate::scene::level::view_time::ViewTime;

/// Clocks that scroll the refractive water's maps and run its rain ripples.
///
/// They are summed in `f64` at each frame's flow, wind and rain, so a change of these changes the speed of the maps and
/// never their position. `RefractiveWaterScroll` wraps each read to its map's repeat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct WaterFlow {
  /// Seconds scaled by the flow setting, which scroll the caustics.
  pub seconds: f64,
  /// Seconds at the pace of the normals, `clamp(0.97 * wind, 0.45, 0.97)` with the floor scaled by the calm flow.
  pub waves: f64,
  /// Seconds at the pace of the heights, `clamp(0.67 * wind, 0.3, 0.67)` with the floor scaled by the calm flow.
  pub heights: f64,
  /// Scroll of the wind layer: seconds scaled by the wind's strength, along its direction at the time.
  pub gusts: [f64; 2],
  /// Seconds at the pace of the rain ripples, from the rain's density by `RIPPLE_RAIN`. The flow setting does not
  /// affect them.
  pub ripples: f64,
}

impl WaterFlow {
  /// Factor from the rain's density to the pace of the ripples, then the least and the most pace.
  const RIPPLE_RAIN: (f64, f64, f64) = (1.6, 0.65, 1.0);

  /// Advances the clocks by the view's time step under this frame's settings and weather.
  pub(crate) fn advance(
    &mut self,
    time: ViewTime,
    settings: &RenderRefractiveWaterSettings,
    WaterWeather { wind, rain }: WaterWeather,
  ) {
    let step: f64 = time.get_advance();
    let elapsed: f64 = step * f64::from(settings.flow);
    let strength: f64 = f64::from(wind.get_strength());
    let calm_flow: f64 = f64::from(settings.calm_flow);
    let pace = |most: f64, least: f64| (most * strength).max(least * calm_flow).min(most);
    let (rain_scale, rain_least, rain_most): (f64, f64, f64) = Self::RIPPLE_RAIN;

    self.seconds += elapsed;
    self.waves += elapsed * pace(0.97, 0.45);
    self.heights += elapsed * pace(0.67, 0.3);
    self.ripples += step * (f64::from(rain) * rain_scale).clamp(rain_least, rain_most);
    // `Wind_Dir`: the wind's direction, turned by a quarter.
    let (sine, cosine): (f64, f64) = (f64::from(wind.direction) + std::f64::consts::FRAC_PI_2).sin_cos();

    self.gusts[0] += elapsed * strength * cosine;
    self.gusts[1] += elapsed * strength * sine;
  }
}
