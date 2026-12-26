use serde::{Deserialize, Serialize};
use xrf_audio_scene::{AudioGains, AudioVolumes};
use xrf_setting_schema::SettingSchema;

/// Game sound volumes, each from 0 to 1, and the share of them heard in the background.
///
/// They replace X-Ray's `snd_volume_eff` and `snd_volume_music`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameAudioSettings {
  pub volumes: AudioVolumes,
  /// Share of the master volume heard while the game is in the background, from 0 (silent, the default) to 1.
  #[serde(default)]
  #[setting(min = 0, max = 1)]
  pub background: f32,
}

impl GameAudioSettings {
  /// Returns the mixer gains, with the master scaled by the background share when `is_background`.
  pub fn get_gains(&self, is_background: bool) -> AudioGains {
    if is_background {
      self.volumes.get_background_gains(self.background)
    } else {
      self.volumes.get_gains()
    }
  }
}
