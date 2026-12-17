use serde::Deserialize;

use crate::settings::audio_settings::AudioSettings;

/// The audio settings as the preferences hold them: as written now, or as written before the background share, with a
/// flag muting the background in its place. Only ever read, so the flag is gone once the settings are next kept.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredAudioSettings {
  #[serde(flatten)]
  settings: AudioSettings,
  /// Never stored beside a share.
  is_muted_in_background: Option<bool>,
}

impl From<StoredAudioSettings> for AudioSettings {
  /// A flag muting the background is none of the master, one that does not is all of it.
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
