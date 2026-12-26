use std::time::Duration;

/// Clocks of a level's sound in one frame.
///
/// Schedules follow the level's clock (`SoundTime`), which a pause holds and a sequence sets. The audio mixer never
/// stops, so sounds are sent dated on the audio's clock, which is the frames' own.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SoundClock {
  /// Level's clock, held while its host pauses, except for paused steps.
  pub level: Duration,
  /// Lead of the frames' clock over the level's: every pause the level was driven through, less the steps within it.
  pub behind: Duration,
}

impl SoundClock {
  /// Returns the audio's clock: the level's plus `behind`.
  pub(crate) fn get_audio(&self) -> Duration {
    self.level + self.behind
  }
}
