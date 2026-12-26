use crate::host::world_level_weather::WorldLevelWeather;
use crate::weather::weather_ambients::WeatherAmbients;

/// Weather data the ambient effects read each frame: the keyframes' ambients, and the level's ambients and effects.
#[derive(Clone, Copy)]
pub(crate) struct AmbientFrame<'a> {
  pub ambients: &'a WeatherAmbients,
  pub level: &'a WorldLevelWeather,
}
