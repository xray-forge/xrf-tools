/// Weather and time panel request, applied as the console applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum DeveloperWeatherRequest {
  /// Plays cycle `name`, fading, or switching at once when `is_cut`.
  Cycle { name: String, is_cut: bool },
  /// Plays the named effect, or stops the current one for `None`.
  Effect(Option<String>),
  /// Advances game time to the time of day, `hh:mm`.
  TimeOfDay(String),
  /// Sets game seconds per real second.
  TimeFactor(f32),
  /// Holds the ticks, or resumes them for `false`.
  Pause(bool),
  /// Runs this many ticks, then holds.
  Step(u64),
}
