use serde::{Deserialize, Serialize};
use xrf_audio::{AudioGains, AudioOutputChoice, AudioSpatialization};
use xrf_audio_scene::AudioVolumes;
use xrf_editor_core::preferences::PreferenceKey;
use xrf_setting_schema::SettingSchema;

/// How the application plays sound, kept by the backend between runs so it holds before any page loads; stored
/// settings that no longer read fall back to the defaults.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSettings {
  /// The device sound plays on.
  pub output: AudioOutputChoice,
  pub volumes: AudioVolumes,
  /// Share of the master volume heard while no window of the application has the focus, from 0 (silent, the default) to
  /// 1 (as in the foreground).
  #[serde(default)]
  pub background: f32,
  /// Whether spatial sounds go through the HRTF for headphones or are panned for speakers; older settings without it
  /// take headphones.
  #[serde(default)]
  pub spatialization: AudioSpatialization,
}

impl AudioSettings {
  pub(crate) const PREFERENCE_KEY: PreferenceKey = PreferenceKey::new("audio.settings");

  /// The settings with every volume held to its schema's range, and the background share to the same one.
  pub fn clamp(&self) -> Self {
    let mut volumes: AudioVolumes = self.volumes.clone();

    volumes.hold_to_bounds();

    Self {
      volumes,
      background: if self.background.is_nan() {
        0.0
      } else {
        self.background.clamp(0.0, 1.0)
      },
      ..self.clone()
    }
  }

  /// The mixer's gains at these volumes, in the background at the background share of the master.
  pub fn get_gains(&self, is_in_background: bool) -> AudioGains {
    if is_in_background {
      self.volumes.get_background_gains(self.background)
    } else {
      self.volumes.get_gains()
    }
  }
}

impl Default for AudioSettings {
  fn default() -> Self {
    Self {
      output: AudioOutputChoice::SystemDefault,
      volumes: AudioVolumes::default(),
      background: 0.0,
      spatialization: AudioSpatialization::default(),
    }
  }
}
