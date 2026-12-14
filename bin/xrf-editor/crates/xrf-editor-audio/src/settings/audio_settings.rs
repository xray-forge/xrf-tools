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
  /// Whether sound falls silent while no window of the application has the focus.
  pub is_muted_in_background: bool,
  /// Whether spatial sounds go through the HRTF for headphones or are panned for speakers; older settings without it
  /// take headphones.
  #[serde(default)]
  pub spatialization: AudioSpatialization,
}

impl AudioSettings {
  pub(crate) const PREFERENCE_KEY: PreferenceKey = PreferenceKey::new("audio.settings");

  /// The settings with every volume held to its schema's range.
  pub fn clamp(&self) -> Self {
    let mut volumes: AudioVolumes = self.volumes.clone();

    volumes.hold_to_bounds();

    Self {
      volumes,
      ..self.clone()
    }
  }

  /// The mixer's gains at these volumes, the master silent in the background when the settings mute it there.
  pub fn get_gains(&self, is_in_background: bool) -> AudioGains {
    let is_muted: bool = self.is_muted_in_background && is_in_background;

    AudioGains {
      master: if is_muted { 0.0 } else { self.volumes.master },
      ..self.volumes.get_gains()
    }
  }
}

impl Default for AudioSettings {
  fn default() -> Self {
    Self {
      output: AudioOutputChoice::SystemDefault,
      volumes: AudioVolumes::default(),
      is_muted_in_background: true,
      spatialization: AudioSpatialization::default(),
    }
  }
}
