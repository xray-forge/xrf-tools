use std::sync::Arc;

use crate::decode::decoded_sound::DecodedSound;
use crate::decode::stream::stream_control::StreamControl;
use crate::decode::stream::stream_reader::StreamReader;

/// Source of a voice's frames.
#[derive(Debug)]
pub enum VoiceSource {
  /// Fully decoded sound, shared by every voice that plays it.
  Decoded {
    sound: Arc<DecodedSound>,
    /// Frame to start at, clamped to the sound.
    start_frame: u64,
    /// Whether the voice repeats the sound until stopped.
    is_looped: bool,
  },
  /// Sound decoded as it plays, read by this voice alone. The stream sets its start, and its control sets looping.
  Streamed(StreamReader),
}

impl VoiceSource {
  /// Returns the source frame the voice starts at.
  pub(crate) fn get_start_frame(&self) -> u64 {
    match self {
      Self::Decoded { sound, start_frame, .. } => (*start_frame).min(sound.get_frames_count() as u64),
      Self::Streamed(reader) => reader.get_start_frame(),
    }
  }

  /// Returns the control of the voice's stream, or `None` for a decoded sound.
  pub(crate) fn get_stream_control(&self) -> Option<StreamControl> {
    match self {
      Self::Decoded { .. } => None,
      Self::Streamed(reader) => Some(reader.get_control()),
    }
  }
}
