use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Runtime};
use xrf_editor_core::TauriResult;
use xrf_editor_core::preferences::Preferences;

use crate::settings::audio_settings::AudioSettings;
use crate::settings::stored_audio_settings::StoredAudioSettings;

/// Audio settings, read from the backend's preferences at plugin setup and written back on each change.
pub struct AudioSettingsStore {
  /// Preferences of the application, or `None` when they cannot be opened and the settings last only for this run.
  preferences: Option<Preferences>,
  settings: Mutex<AudioSettings>,
}

impl AudioSettingsStore {
  /// Opens the store with the saved settings, or the defaults when none are saved or they cannot be read.
  pub fn open<R: Runtime>(application: &AppHandle<R>) -> Self {
    let preferences: Option<Preferences> = Preferences::open(application)
      .inspect_err(|error| log::error!("Audio settings last this run only: {error}"))
      .ok();
    let settings: AudioSettings = preferences
      .as_ref()
      .and_then(|preferences| preferences.read::<StoredAudioSettings>(AudioSettings::PREFERENCE_KEY))
      .map(AudioSettings::from)
      .unwrap_or_default()
      .clamp();

    Self {
      preferences,
      settings: Mutex::new(settings),
    }
  }

  pub fn get(&self) -> AudioSettings {
    self.settings.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Stores `settings` with every volume clamped to its range, and returns them as stored.
  ///
  /// # Errors
  ///
  /// Returns an error when the preferences cannot be written; the settings still apply for this run.
  pub fn set(&self, settings: &AudioSettings) -> TauriResult<AudioSettings> {
    let settings: AudioSettings = settings.clamp();

    *self.settings.lock().unwrap_or_else(PoisonError::into_inner) = settings.clone();

    if let Some(preferences) = &self.preferences {
      preferences.write(AudioSettings::PREFERENCE_KEY, &settings)?;
    }

    Ok(settings)
  }
}
