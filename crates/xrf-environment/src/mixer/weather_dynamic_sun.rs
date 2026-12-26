/// The astronomical sun at a time of day, as `calculate_dynamic_sun_dir` computes it
/// ([`crate::WeatherSunSource::dynamic`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherDynamicSun {
  /// The direction sunlight travels, at unit length.
  pub direction: [f32; 3],
  /// The share of the sun's colour left as it sets, 0 to 1.
  pub blend: f32,
}
