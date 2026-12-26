use crate::voice::playback::audio_voice_state::AudioVoiceState;

/// State and position of a voice, as last reported by the audio thread.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AudioVoicePlayback {
  pub state: AudioVoiceState,
  /// Source frame playing now, wrapped into the sound for a looping one.
  pub frame: u64,
}
