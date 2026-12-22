use std::time::Duration;

/// The two clocks a level's sound is told in a frame. What it plays goes on with the level's clock, which its host's
/// pause holds and a sequence sets (`SoundTime`); the audio's mixer never stops, so the audio's clock is the frames'
/// own, the level's plus every pause since, and each sound is sent dated on it, so what a pause held goes on from where
/// it stood.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SoundClock {
  /// The level's clock, standing still while its host pauses and moving by a paused step.
  pub level: Duration,
  /// How far the frames' clock has run past the level's: every pause it was driven through, less its steps.
  pub behind: Duration,
}

impl SoundClock {
  /// Returns the audio's clock: the level's, plus every pause since.
  pub(crate) fn get_audio(&self) -> Duration {
    self.level + self.behind
  }
}
