use xrf_environment::WeatherEffectTimeline;

/// Weather effect playing over the cycle, with the game seconds it has left.
pub(crate) struct PlayingEffect {
  pub timeline: WeatherEffectTimeline,
  pub remaining: f32,
}
