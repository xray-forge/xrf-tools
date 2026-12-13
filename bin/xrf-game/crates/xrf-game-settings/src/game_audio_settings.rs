use serde::{Deserialize, Serialize};
use xrf_audio::{AudioGains, AudioVolumes};

/// Game sound volumes, the audio crate's contract as the desktop app keeps it, each from 0 to 1, in place of X-Ray's
/// `snd_volume_eff` and `snd_volume_music`, and the share of them heard while the game is in the background.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAudioSettings {
  pub volumes: AudioVolumes,
  /// Share of the master volume heard while the game is in the background, from 0 (silent, the default) to 1 (as in
  /// the foreground). Settings stored before it read as silent.
  #[serde(default)]
  pub background: f32,
}

impl GameAudioSettings {
  /// Clamps every volume and the background share to `[0, 1]`, a share of NaN as silence.
  pub fn hold_to_bounds(&mut self) {
    self.volumes = self.volumes.clamp();
    self.background = if self.background.is_nan() {
      0.0
    } else {
      self.background.clamp(0.0, 1.0)
    };
  }

  /// Returns the mixer gains: the volumes, in the background at the background share of the master.
  pub fn get_gains(&self, is_background: bool) -> AudioGains {
    if is_background {
      self.volumes.get_background_gains(self.background)
    } else {
      self.volumes.get_gains()
    }
  }
}
