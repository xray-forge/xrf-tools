use std::fmt::{Display, Formatter};

/// Refusal of a request to the audio thread.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AudioError {
  /// Every voice slot of the mixer's pool is playing.
  VoicesExhausted,
  /// The World and Ambience buses hold every voice they may ([`crate::AudioEngineSettings::world_voices_count`]); the
  /// rest of the pool is kept for Music and Previews.
  VoicesCapped,
  /// The command ring is full because the audio thread has not taken commands for a while, as when no device plays.
  CommandsFull,
  /// Every tap the mixer can hand back is still held by it or on its way back: taps were opened too fast.
  TapsBusy,
}

impl Display for AudioError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(match self {
      Self::VoicesExhausted => "every voice is playing",
      Self::VoicesCapped => "every voice the world and ambience may hold is playing",
      Self::CommandsFull => "the audio thread is not taking commands",
      Self::TapsBusy => "the audio thread has not let go of the taps opened before",
    })
  }
}

impl std::error::Error for AudioError {}
