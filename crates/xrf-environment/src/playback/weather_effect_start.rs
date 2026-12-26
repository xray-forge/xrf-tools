use crate::playback::weather_played_keyframe::WeatherPlayedKeyframe;

/// The state a weather effect starts from.
#[derive(Clone, Copy, Debug)]
pub struct WeatherEffectStart<'a> {
  pub name: &'a str,
  /// The effect's keyframes, sorted by their time from its start.
  pub effect: &'a [WeatherPlayedKeyframe],
  /// The cycle it plays over, sorted by time.
  pub cycle: &'a [WeatherPlayedKeyframe],
  /// The pair the cycle blends at the start, `Current[0]` and `Current[1]`.
  pub current: &'a [WeatherPlayedKeyframe; 2],
  /// Start time, in seconds since midnight.
  pub time: f32,
  /// Game seconds per real second, which sets the length of the lead-in.
  pub factor: f32,
}
