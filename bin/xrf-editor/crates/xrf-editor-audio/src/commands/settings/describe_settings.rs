use tauri::State;

use crate::settings::{AudioSettings, AudioSettingsStore};

/// Returns the application's audio settings: device, volumes, background share and spatialization.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_settings")]
pub(crate) fn audio_describe_settings(store: State<'_, AudioSettingsStore>) -> AudioSettings {
  store.get()
}
