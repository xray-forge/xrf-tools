use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxSourceEditor};

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;
use crate::game_settings_load::GameSettingsFile;

impl GameSettings {
  /// Saves `changes` into the first existing file of `files`, else the first, creating it. Changes apply over the
  /// file's own settings, so run-only `--preset` and `--set` values stay out. Only the lines of the settings that
  /// change are written, the rest of the file staying as typed: a setting is set where the file says it, else in its
  /// group's section, and one back at its preset's value is taken out. Rejected changes are logged and skipped.
  /// Returns the written file.
  ///
  /// # Errors
  ///
  /// Returns why the file cannot be read or written, left as it was then, or that `files` is empty.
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

  /// Writes the lines `changes` change in the file at `path`, or a new file where there is none.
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

    for entry in settings.get_entries() {
      if !saved.contains(&entry) {
        Self::write_entry(&mut editor, &ltx, &entry, defaults.contains(&entry))?;
      }
    }

    editor.write_to_path(path)
  }

  /// A settings file that names the default preset and changes nothing over it.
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

  /// Writes `entry` into `editor`, the file `ltx` was read from: taken out where it `is_default`, else set.
  fn write_entry(editor: &mut LtxSourceEditor, ltx: &Ltx, entry: &GameSettingEntry, is_default: bool) -> XrfResult {
    let fields: Vec<(&str, &str)> = Self::list_fields(ltx, &entry.path);

    // A section with parents says it outright: taken out, theirs would hold.
    if is_default && !fields.iter().any(|(section, _)| editor.is_inheriting(section)) {
      return fields.iter().try_for_each(|(section, key)| editor.remove(section, key));
    }

    // The last field to say a setting is the one that holds.
    if let Some((section, key)) = fields.last() {
      return editor.set(section, key, &entry.value);
    }

    let Some((group, key)) = entry.path.rsplit_once(Self::SEPARATOR) else {
      return Ok(());
    };

    // A section an included file declares is refused by `set`: declared here too, the file would no longer read.
    if !ltx.has_section(group) && !editor.has_section(group) {
      editor.set_section(group, &[])?;
    }

    editor.set(group, key, &entry.value)
  }

  /// The section and key of each field of `ltx` that says the setting at `path`, in any spelling, in the file's order.
  fn list_fields<'a>(ltx: &'a Ltx, path: &str) -> Vec<(&'a str, &'a str)> {
    let keys: Vec<String> = Self::list_keys(path);

    ltx
      .iter()
      .flat_map(|(section, fields)| fields.iter().map(move |(key, _)| (section, key)))
      .filter(|(section, key)| Self::list_keys(&Self::format_field_path(section, key)) == keys)
      .collect()
  }
}
