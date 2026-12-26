use xrf_environment::WeatherDescriptor;
use xrf_error::XrfResult;

use crate::contract::weather::world_weather_transition::WorldWeatherTransition;

/// Weather cycle read by name on a loader thread, tagged with the level and request it was read for.
pub(crate) struct WeatherLoad {
  pub level: u64,
  pub request: u64,
  pub transition: WorldWeatherTransition,
  pub read: XrfResult<Vec<WeatherDescriptor>>,
}
