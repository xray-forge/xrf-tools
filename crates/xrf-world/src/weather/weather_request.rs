use crate::contract::weather::world_weather_play::WorldWeatherPlay;
use crate::contract::weather::world_weather_transition::WorldWeatherTransition;

/// Last weather a viewport was asked to play, with its transition.
pub(crate) struct WeatherRequest {
  pub play: WorldWeatherPlay,
  pub transition: WorldWeatherTransition,
}
