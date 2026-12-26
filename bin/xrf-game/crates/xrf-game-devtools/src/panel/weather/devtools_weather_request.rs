/// Weather and time panel request, applied as the console applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum DevtoolsWeatherRequest {
  /// Plays cycle `name`, fading, or switching at once when `is_cut`.
  Cycle { name: String, is_cut: bool },
  /// Plays the named effect, or stops the current one for `None`.
  Effect(Option<String>),
  /// Moves game time forward to the time of day, `hh:mm`.
  TimeOfDay(String),
  /// Sets game seconds per real second.
  TimeFactor(f32),
  /// Pauses the ticks, or resumes them for `false`.
  Pause(bool),
  /// Runs this many ticks, then pauses.
  Step(u64),
}
