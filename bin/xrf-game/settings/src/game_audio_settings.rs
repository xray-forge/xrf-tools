use serde::{Deserialize, Serialize};
use xrf_audio::AudioVolumes;

/// Game sound volumes, the audio crate's contract as the desktop app keeps it, each from 0 to 1, in place of X-Ray's
/// `snd_volume_eff` and `snd_volume_music`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAudioSettings {
  pub volumes: AudioVolumes,
}

impl GameAudioSettings {
  /// Clamps every volume to `[0, 1]`.
  pub fn hold_to_bounds(&mut self) {
    self.volumes = self.volumes.clamp();
  }
}
