use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_store::{Store, StoreBuilder};

use crate::directories::EditorDirectories;
use crate::preferences::preference_key::PreferenceKey;
use crate::preferences::preference_store::PreferenceStore;
use crate::tauri_result::TauriResult;

/// Preferences the backend keeps between runs in the application data, separate from the page's local storage.
///
/// Every opener shares one store per file, so the window and the plugins never overwrite each other's writes.
#[derive(Clone)]
pub struct Preferences {
  store: Arc<dyn PreferenceStore>,
}

impl Preferences {
  /// Time without writes before the store is saved to disk.
  const AUTO_SAVE_DEBOUNCE: Duration = Duration::from_secs(1);

  /// Opens the preferences file, which its first write creates.
  pub fn open<R: Runtime>(application: &AppHandle<R>) -> TauriResult<Self> {
    let path: PathBuf = application
      .state::<EditorDirectories>()
      .get_preferences_file()
      .ok_or_else(|| String::from("No application data directory to keep the preferences in"))?;

    let store: Arc<Store<R>> = StoreBuilder::new(application, path)
      .auto_save(Self::AUTO_SAVE_DEBOUNCE)
      .build()
      .map_err(|error| format!("Failed to open the preference store: {error}"))?;

    Ok(Self { store })
  }

  /// Reads one preference. A value that does not parse as `T` is logged and treated as missing.
  pub fn read<T: DeserializeOwned>(&self, key: PreferenceKey) -> Option<T> {
    let value: Value = self.store.get(key.as_str())?;

    match serde_json::from_value(value) {
      Ok(value) => Some(value),
      Err(error) => {
        log::warn!(
          "Ignoring the stored '{}' preference, which does not read as one: {error}",
          key.as_str()
        );

        None
      }
    }
  }

  /// Writes one preference; the store saves it to disk after a short delay.
  pub fn write<T: Serialize>(&self, key: PreferenceKey, value: &T) -> TauriResult<()> {
    let value: Value = serde_json::to_value(value)
      .map_err(|error| format!("Failed to write the '{}' preference: {error}", key.as_str()))?;

    self.store.set(key.as_str(), value);

    Ok(())
  }

  /// Saves the preferences to disk now.
  pub fn flush(&self) -> TauriResult<()> {
    self
      .store
      .save()
      .map_err(|error| format!("Failed to save the preferences: {error}"))
  }
}
