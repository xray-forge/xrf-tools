/// The astronomical sun at a time of day, `calculate_dynamic_sun_dir`'s answer
/// ([`crate::WeatherSunSource::dynamic`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherDynamicSun {
  /// The direction its light travels, at unit length.
  pub direction: [f32; 3],
  /// How much of the sun's colour is left as it sets, 0 to 1.
  pub blend: f32,
}
