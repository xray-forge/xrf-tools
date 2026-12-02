use xrf_audio::AudioServer;

use crate::sound::SequenceSoundTee;

/// Audio for shown levels: the application's audio server and the tee copying frames to a running sequence. The server
/// always runs, playing to nothing without a device, so behaviour is the same either way.
#[derive(Clone)]
pub struct LevelAudio {
  pub server: AudioServer,
  pub sequences: SequenceSoundTee,
}

impl LevelAudio {
  pub fn new(server: AudioServer) -> Self {
    Self {
      server,
      sequences: SequenceSoundTee::default(),
    }
  }
}
