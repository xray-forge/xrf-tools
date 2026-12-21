use xrf_setting_schema::{SettingField, SettingNode, SettingSchema, SettingValue, SettingWords};

use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// What stands between the keys of a setting's path.
  pub(crate) const SEPARATOR: &'static str = ".";

  /// Lists every setting in path order as the console and the file write it (`SettingWords::format`).
  pub fn get_entries(&self) -> Vec<GameSettingEntry> {
    let mut entries: Vec<GameSettingEntry> = SettingWords::list_entries(self, Self::SEPARATOR)
      .into_iter()
      .map(|(path, value)| GameSettingEntry { path, value })
      .collect();

    entries.sort_by(|left, right| left.path.cmp(&right.path));

    entries
  }

  /// Sets the setting at dotted `path` (snake or camel case) to `value`, read as the console and the file write it
  /// (`SettingWords::parse`) and the settings held to their bounds; returns it as it now reads. A value refused
  /// changes nothing.
  ///
  /// # Errors
  ///
  /// Returns why the path names no setting or the value is not one it takes.
  pub fn set_entry(&mut self, path: &str, value: &str) -> Result<GameSettingEntry, String> {
    let keys: Vec<String> = Self::list_keys(path);
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let described: SettingNode = Self::describe();
    let Some(field) = described.find_field(keys.iter().copied()) else {
      return Err(match self.read_setting(&keys) {
        Err(refusal) => refusal.to_string(),
        Ok(_) => format!("'{path}' names no setting"),
      });
    };
    let parsed: Option<SettingValue> = SettingWords::parse(field, value)?;
    let set: Option<SettingValue> = self.set_setting(&keys, parsed).map_err(|refusal| refusal.to_string())?;

    Ok(GameSettingEntry {
      path: Self::format_path(&keys),
      value: SettingWords::format(&field.kind, set.as_ref()),
    })
  }

  /// Writes `value` of the setting at dotted `path` in its words, as `set_entry` reads them back; `None` for a path
  /// that names no setting.
  pub fn format_entry(path: &str, value: Option<&SettingValue>) -> Option<String> {
    let keys: Vec<String> = Self::list_keys(path);
    let described: SettingNode = Self::describe();
    let field: &SettingField = described.find_field(keys.iter().map(String::as_str))?;

    Some(SettingWords::format(&field.kind, value))
  }

  /// Splits dotted `path`, snake or camel case, into the keys the schema names its setting by (`frame_rate` as
  /// `frameRate`).
  pub(crate) fn list_keys(path: &str) -> Vec<String> {
    path
      .split(Self::SEPARATOR)
      .map(SettingWords::format_camel_case)
      .collect()
  }

  /// Joins `keys`, as typed access lists them, into the dotted snake-case path the console and the file name a setting
  /// by.
  pub fn format_path(keys: &[&str]) -> String {
    SettingWords::format_path(keys, Self::SEPARATOR)
  }
}
