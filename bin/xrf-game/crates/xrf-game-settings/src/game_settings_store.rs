use std::path::PathBuf;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;

use crate::game_loaded_settings::GameLoadedSettings;
use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;
use crate::game_settings_changes::GameSettingsChanges;
use crate::game_settings_group::GameSettingsGroup;

/// Settings of the run and the only place they change.
///
/// Changes are kept by group until the game applies them, and until saved for the settings file.
#[derive(Clone, Debug)]
pub struct GameSettingsStore {
  settings: GameSettings,
  /// Preset the settings start from, whose value resets a setting.
  preset: GamePreset,
  /// Candidate settings files, best first.
  files: Vec<PathBuf>,
  /// Settings set since the last save, by path, with their values.
  unsaved: BTreeMap<String, String>,
  changes: GameSettingsChanges,
}

impl GameSettingsStore {
  /// Creates a store over the settings in `loaded`, saving to the first existing file in `files`, else the first.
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

  /// Lists the settings whose values are not the preset's, in path order.
  pub fn get_changed_entries(&self) -> Vec<GameSettingEntry> {
    let preset: Vec<GameSettingEntry> = self.preset.get_settings().get_entries();

    self
      .get_entries()
      .into_iter()
      .filter(|entry| !preset.contains(entry))
      .collect()
  }

  /// Sets the setting at `path` to `value`, clamped, and returns it as it now reads.
  ///
  /// The change is kept for its group and for saving.
  ///
  /// # Errors
  ///
  /// Returns the reason when the path names no setting or the value is refused.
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

  /// Saves unsaved changes (`GameSettings::save_changes`) and returns the written file; `None` when there are none.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written; the changes are kept for another save.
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
