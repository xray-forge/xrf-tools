use serde::{Deserialize, Serialize};
use xrf_audio::{AudioGains, AudioOutputChoice, AudioSpatialization};
use xrf_audio_scene::AudioVolumes;
use xrf_editor_core::preferences::PreferenceKey;
use xrf_setting_schema::SettingSchema;

/// Audio settings of the application, stored by the backend so they apply before any page loads.
///
/// Stored settings that can no longer be read fall back to the defaults.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSettings {
  /// Device sound plays on.
  pub output: AudioOutputChoice,
  pub volumes: AudioVolumes,
  /// Share of the master volume heard while no window has the focus, from 0 (silent, the default) to 1 (as in the
  /// foreground).
  #[serde(default)]
  pub background: f32,
  /// Whether spatial sounds use the HRTF for headphones, the default, or are panned for speakers.
  #[serde(default)]
  pub spatialization: AudioSpatialization,
}

impl AudioSettings {
  pub(crate) const PREFERENCE_KEY: PreferenceKey = PreferenceKey::new("audio.settings");

  /// Returns the settings with every volume clamped to its schema's range and the background share to 0 to 1.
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

  /// Returns the mixer's gains for these volumes, with the master scaled by the background share in the background.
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
