use xrf_setting_schema::{SettingEntry, SettingField, SettingNode, SettingSchema, SettingValue};

use crate::game_setting_entry::GameSettingEntry;
use crate::game_setting_words::GameSettingWords;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// Lists every setting in path order as the console and the file write it (`GameSettingWords::format`).
  pub fn get_entries(&self) -> Vec<GameSettingEntry> {
    let described: SettingNode = Self::describe();
    let mut entries: Vec<GameSettingEntry> = self
      .list_settings()
      .into_iter()
      .filter_map(|SettingEntry { keys, value }| {
        let field: &SettingField = described.find_field(keys.iter().copied())?;

        Some(GameSettingEntry {
          path: Self::format_path(&keys),
          value: GameSettingWords::format(&field.kind, value.as_ref()),
        })
      })
      .collect();

    entries.sort_by(|left, right| left.path.cmp(&right.path));

    entries
  }

  /// Sets the setting at dotted `path` (snake or camel case) to `value`, read as the console and the file write it
  /// (`GameSettingWords::parse`) and the settings held to their bounds; returns it as it now reads. A value refused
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
    let parsed: Option<SettingValue> = GameSettingWords::parse(field, value)?;
    let set: Option<SettingValue> = self.set_setting(&keys, parsed).map_err(|refusal| refusal.to_string())?;

    Ok(GameSettingEntry {
      path: Self::format_path(&keys),
      value: GameSettingWords::format(&field.kind, set.as_ref()),
    })
  }

  /// Writes `value` of the setting at dotted `path` in its words, as `set_entry` reads them back; `None` for a path
  /// that names no setting.
  pub fn format_entry(path: &str, value: Option<&SettingValue>) -> Option<String> {
    let keys: Vec<String> = Self::list_keys(path);
    let described: SettingNode = Self::describe();
    let field: &SettingField = described.find_field(keys.iter().map(String::as_str))?;

    Some(GameSettingWords::format(&field.kind, value))
  }

  /// Splits dotted `path`, snake or camel case, into the keys the schema names its setting by (`frame_rate` as
  /// `frameRate`).
  pub(crate) fn list_keys(path: &str) -> Vec<String> {
    path.split('.').map(Self::format_camel_case).collect()
  }

  /// Joins `keys`, as typed access lists them, into the dotted snake-case path the console and the file name a setting
  /// by.
  pub fn format_path(keys: &[&str]) -> String {
    keys
      .iter()
      .map(|key| Self::format_snake_case(key))
      .collect::<Vec<String>>()
      .join(".")
  }

  /// Converts a stored name to the file's snake case, such as `shadowRadius` to `shadow_radius`.
  pub(crate) fn format_snake_case(name: &str) -> String {
    let mut formatted: String = String::with_capacity(name.len() + 4);

    for character in name.chars() {
      if character.is_ascii_uppercase() {
        formatted.push('_');
        formatted.push(character.to_ascii_lowercase());
      } else {
        formatted.push(character);
      }
    }

    formatted
  }

  /// Converts a name to stored camel case, such as `shadow_radius` to `shadowRadius`; an underscore before a digit,
  /// which has no case, stays, so `wpn_1` is stored as written.
  pub(crate) fn format_camel_case(name: &str) -> String {
    let mut formatted: String = String::with_capacity(name.len());
    let mut is_upper: bool = false;

    for character in name.trim().chars() {
      if character == '_' {
        is_upper = true;
      } else if is_upper && character.is_ascii_digit() {
        formatted.push('_');
        formatted.push(character);
        is_upper = false;
      } else if is_upper {
        formatted.extend(character.to_uppercase());
        is_upper = false;
      } else {
        formatted.push(character);
      }
    }

    formatted
  }
}
