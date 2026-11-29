/// What the weather and time panel asked of the game, for the game to set as the console sets it.
#[derive(Clone, Debug, PartialEq)]
pub enum DeveloperWeatherAsk {
  /// Play the cycle `name`, fading over, or at once where `is_cut`.
  Cycle { name: String, is_cut: bool },
  /// Play the effect named, or stop the one playing for none.
  Effect(Option<String>),
  /// Move the game's time forward to the time of day, `hh:mm`.
  TimeOfDay(String),
  /// Run the day at this many game seconds a second.
  TimeFactor(f32),
  /// Hold the game's ticks still, or let them run again for false.
  Pause(bool),
  /// Run the game this many ticks, then hold it still.
  Step(u64),
}
