use crate::contract::weather::world_weather_play::WorldWeatherPlay;
use crate::contract::weather::world_weather_transition::WorldWeatherTransition;

/// What a viewport was last asked to play, and how it takes over.
pub(crate) struct WeatherRequest {
  pub play: WorldWeatherPlay,
  pub transition: WorldWeatherTransition,
}
