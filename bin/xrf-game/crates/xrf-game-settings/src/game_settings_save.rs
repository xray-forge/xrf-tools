use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxSourceEditor};
use xrf_setting_schema::SettingWords;

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;
use crate::game_settings_load::GameSettingsFile;

impl GameSettings {
  /// Saves `changes` into the first existing file of `files`, else creates the first, and returns its path.
  ///
  /// Changes apply over the file's settings, so run-only `--preset` and `--set` values are not saved. Only lines of
  /// changed settings are written: a setting is set where the file has it, else in its group's section, and removed
  /// when it equals the preset's value. Rejected changes are logged and skipped.
  ///
  /// # Errors
  ///
  /// Returns an error when `files` is empty or the file cannot be read or written, which leaves it unchanged.
  pub fn save_changes(files: &[PathBuf], changes: &[GameSettingEntry]) -> XrfResult<PathBuf> {
    let path: &Path = files
      .iter()
      .find(|file| file.is_file())
      .or_else(|| files.first())
      .ok_or_else(|| XrfError::not_found("the game has no place for its settings file"))?;

    Self::write_changes(path, changes)
      .map_err(|error| XrfError::invalid(format!("'{}' is left as it was: {error}", path.display())))?;

    Ok(path.to_path_buf())
  }

  /// Writes the lines that `changes` affect in the file at `path`, creating the file when missing.
  fn write_changes(path: &Path, changes: &[GameSettingEntry]) -> XrfResult {
    let (ltx, mut editor): (Ltx, LtxSourceEditor) = if path.is_file() {
      (
        Ltx::read_from_file_standard(path)?,
        LtxSourceEditor::read_from_path(path)?,
      )
    } else {
      (Ltx::new(), Self::create_settings_file()?)
    };
    let file: GameSettingsFile = Self::read_settings_ltx(&ltx, &path.display().to_string());
    let defaults: Self = file.preset.unwrap_or_default().get_settings();
    let saved: Self = defaults.clone().merge(&file.overrides);
    let mut settings: Self = saved.clone();

    for change in changes {
      if let Err(reason) = settings.set_entry(&change.path, &change.value) {
        log::warn!("Setting '{}' not saved: {reason}", change.path);
      }
    }

    let saved: Vec<GameSettingEntry> = saved.get_entries();
    let defaults: Vec<GameSettingEntry> = defaults.get_entries();
    let entries: Vec<GameSettingEntry> = settings.get_entries();
    // A key the player unbound is no entry any more, and no preset binds one.
    let unbound: Vec<GameSettingEntry> = saved
      .iter()
      .filter(|saved| entries.iter().all(|entry| entry.path != saved.path))
      .map(|saved| GameSettingEntry {
        path: saved.path.clone(),
        value: String::from(SettingWords::UNSET),
      })
      .collect();

    for entry in &unbound {
      Self::write_entry(&mut editor, &ltx, entry, true)?;
    }

    for entry in entries {
      if !saved.contains(&entry) {
        Self::write_entry(&mut editor, &ltx, &entry, defaults.contains(&entry))?;
      }
    }

    editor.write_to_path(path)
  }

  /// Creates the text of a settings file that only names the default preset.
  fn create_settings_file() -> XrfResult<LtxSourceEditor> {
    let mut editor: LtxSourceEditor = LtxSourceEditor::new("")?;

    editor.set_section(
      Self::FILE_SECTION,
      &[(
        String::from(Self::PRESET_KEY),
        String::from(GamePreset::default().get_name()),
      )],
    )?;

    Ok(editor)
  }

  /// Writes `entry` into `editor`, over the file parsed as `ltx`, or removes it when it `is_default`.
  fn write_entry(editor: &mut LtxSourceEditor, ltx: &Ltx, entry: &GameSettingEntry, is_default: bool) -> XrfResult {
    let fields: Vec<(&str, &str)> = Self::list_fields(ltx, &entry.path);

    // A section with parents writes the default too, since removing it would leave the parent's value.
    if is_default && !fields.iter().any(|(section, _)| editor.is_inheriting(section)) {
      return fields.iter().try_for_each(|(section, key)| editor.remove(section, key));
    }

    // The last field that sets a setting wins.
    if let Some((section, key)) = fields.last() {
      return editor.set(section, key, &entry.value);
    }

    let Some((group, key)) = entry.path.rsplit_once(Self::SEPARATOR) else {
      return Ok(());
    };

    // `set` refuses a section an included file declares, since declaring it here too would break the file.
    if !ltx.has_section(group) && !editor.has_section(group) {
      editor.set_section(group, &[])?;
    }

    editor.set(group, key, &entry.value)
  }

  /// Lists the section and key of every field of `ltx` that sets the setting at `path`, in any spelling, in file order.
  fn list_fields<'a>(ltx: &'a Ltx, path: &str) -> Vec<(&'a str, &'a str)> {
    let keys: Vec<String> = Self::list_keys(path);

    ltx
      .iter()
      .flat_map(|(section, fields)| fields.iter().map(move |(key, _)| (section, key)))
      .filter(|(section, key)| Self::list_keys(&Self::format_field_path(section, key)) == keys)
      .collect()
  }
}
