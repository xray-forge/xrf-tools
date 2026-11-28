use xrf_world::{WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

/// Where the game's weather plays and is read back: the view's world, which a test stands in for. Each call is short
/// and on the main thread; the world reads a cycle asked on its own workers.
pub(crate) trait GameWeatherView {
  /// Plays `play` from the next frame, taking over as `transition` says.
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition);

  /// Plays the weather effect `name`, or stops the one playing for none.
  fn play_weather_effect(&self, name: Option<&str>);

  /// Where the weather stood when the world last reported it, at most about 100 ms ago; none before its first report
  /// and while nothing plays.
  fn get_weather_report(&self) -> Option<WorldWeatherReport>;
}
