use serde::{Deserialize, Serialize};
use xrf_audio::AudioVolumes;

/// How the game's sound plays: the volumes, the audio's own contract as the desktop app keeps it, each from 0 to 1, in
/// X-Ray's `snd_volume_eff` and `snd_volume_music` place.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAudioSettings {
  pub volumes: AudioVolumes,
}

impl GameAudioSettings {
  /// Holds every volume to `[0, 1]`.
  pub fn hold_to_bounds(&mut self) {
    self.volumes = self.volumes.clamp();
  }
}
