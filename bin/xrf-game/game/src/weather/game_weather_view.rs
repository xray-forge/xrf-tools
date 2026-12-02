use xrf_world::{WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

/// Target where game weather plays and is read back: the view world, or a test double. Each call is short and on the
/// main thread; the world reads asked cycles on its own workers.
pub(crate) trait GameWeatherView {
  /// Plays `play` from the next frame with `transition`.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition);

  /// Plays weather effect `name`, or stops the current one for `None`.
  fn play_weather_effect(&self, name: Option<&str>);

  /// Returns the weather at the last world report, at most about 100 ms old; `None` before the first report and while
  /// nothing plays.
  fn get_weather_report(&self) -> Option<WorldWeatherReport>;
}
