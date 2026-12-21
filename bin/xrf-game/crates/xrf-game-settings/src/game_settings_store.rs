use std::path::PathBuf;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;

use crate::game_loaded_settings::GameLoadedSettings;
use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;
use crate::game_settings_changes::GameSettingsChanges;
use crate::game_settings_group::GameSettingsGroup;

/// Run settings and their single point of change. The shell owns it and lends it to clients in turn (console lines, the
/// bridge through it, later the options menu), which set values here, never on copies. Changes are kept by group until
/// the shell applies them, and unsaved changes are kept for the settings file.
#[derive(Clone, Debug)]
pub struct GameSettingsStore {
  settings: GameSettings,
  /// The preset the run's settings start from, which a setting resets to.
  preset: GamePreset,
  /// Candidate settings files, best first.
  files: Vec<PathBuf>,
  /// Settings set since the last save, by path, with their values.
  unsaved: BTreeMap<String, String>,
  changes: GameSettingsChanges,
}

impl GameSettingsStore {
  /// Creates a store over the run's settings as `loaded`, saving to the first existing file in `files`, else the first.
  pub fn new(loaded: GameLoadedSettings, files: Vec<PathBuf>) -> Self {
    let GameLoadedSettings { preset, settings } = loaded;

    Self {
      settings,
      preset,
      files,
      unsaved: BTreeMap::new(),
      changes: GameSettingsChanges::default(),
    }
  }

  /// Returns the preset the settings start from.
  pub fn get_preset(&self) -> GamePreset {
    self.preset
  }

  /// Returns the current settings.
  pub fn get(&self) -> &GameSettings {
    &self.settings
  }

  /// Lists every setting in path order as the console and file write it.
  pub fn get_entries(&self) -> Vec<GameSettingEntry> {
    self.settings.get_entries()
  }

  /// Sets the setting at `path` to `value`, clamped, and returns it as it now reads; records the change for its group
  /// and for saving.
  ///
  /// # Errors
  ///
  /// Returns why the path names no setting or the value is not accepted.
  pub fn set(&mut self, path: &str, value: &str) -> Result<GameSettingEntry, String> {
    let entry: GameSettingEntry = self.settings.set_entry(path, value)?;

    self.unsaved.insert(entry.path.clone(), entry.value.clone());

    if let Some(group) = GameSettingsGroup::of_path(&entry.path) {
      self.changes.insert(group);
    }

    Ok(entry)
  }

  /// Takes the changes since the last take.
  pub fn take_changes(&mut self) -> GameSettingsChanges {
    std::mem::take(&mut self.changes)
  }

  /// Returns the number of unsaved changes.
  pub fn count_unsaved(&self) -> usize {
    self.unsaved.len()
  }

  /// Saves unsaved changes into the settings file (`GameSettings::save_changes`), returning the written file; `None`
  /// when nothing changed.
  ///
  /// # Errors
  ///
  /// Returns why the file cannot be written; changes are kept for another save.
  pub fn save(&mut self) -> XrfResult<Option<PathBuf>> {
    if self.unsaved.is_empty() {
      return Ok(None);
    }

    let changes: Vec<GameSettingEntry> = self
      .unsaved
      .iter()
      .map(|(path, value)| GameSettingEntry {
        path: path.clone(),
        value: value.clone(),
      })
      .collect();
    let file: PathBuf = GameSettings::save_changes(&self.files, &changes)?;

    self.unsaved.clear();

    Ok(Some(file))
  }
}
