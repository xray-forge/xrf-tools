use serde::Deserialize;

use crate::settings::audio_settings::AudioSettings;

/// Audio settings as read from the preferences, in the current form or the older one with a mute flag in place of the
/// background share.
///
/// Only read, never written, so the flag disappears at the next save.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredAudioSettings {
  #[serde(flatten)]
  settings: AudioSettings,
  /// Older mute flag, never stored together with a share.
  is_muted_in_background: Option<bool>,
}

impl From<StoredAudioSettings> for AudioSettings {
  /// Converts the settings, reading a set mute flag as a share of 0 and a cleared one as 1.
  fn from(stored: StoredAudioSettings) -> Self {
    let StoredAudioSettings {
      settings,
      is_muted_in_background,
    } = stored;

    Self {
      background: match is_muted_in_background {
        Some(true) => 0.0,
        Some(false) => 1.0,
        None => settings.background,
      },
      ..settings
    }
  }
}
