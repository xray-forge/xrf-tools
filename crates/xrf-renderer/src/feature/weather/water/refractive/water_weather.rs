use xrf_renderer_contract::RenderWind;

/// Weather that moves the refractive water's maps this frame: the wind, and the density of the falling rain, zero once
/// it stops.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct WaterWeather {
  pub wind: RenderWind,
  pub rain: f32,
}
