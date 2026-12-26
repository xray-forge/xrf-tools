use xrf_world::{WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

/// View that plays the game's weather: the world, or a test double.
///
/// Calls are short and made on the main thread, while the world reads requested cycles on its workers.
pub trait GameWeatherView {
  /// Plays `play` from the next frame with `transition`.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition);

  /// Plays weather effect `name`, or stops the current one for `None`.
  fn play_weather_effect(&self, name: Option<&str>);

  /// Returns the world's last weather report, at most about 100 ms old, or `None` while nothing plays or was reported.
  fn get_weather_report(&self) -> Option<WorldWeatherReport>;
}
