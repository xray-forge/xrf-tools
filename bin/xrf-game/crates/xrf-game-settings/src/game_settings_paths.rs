use xrf_setting_schema::{SettingField, SettingNode, SettingSchema, SettingValue, SettingWords};

use crate::game_binding_path::GameBindingPath;
use crate::game_binding_settings::GameBindingSettings;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// Separator of the keys in a setting's path.
  pub(crate) const SEPARATOR: &'static str = ".";

  /// Lists every setting in path order as the console and the file write it, and each key binding of the player's.
  pub fn get_entries(&self) -> Vec<GameSettingEntry> {
    let mut entries: Vec<GameSettingEntry> = SettingWords::list_entries(self, Self::SEPARATOR)
      .into_iter()
      .map(|(path, value)| GameSettingEntry { path, value })
      .chain(self.list_bindings())
      .collect();

    entries.sort_by(|left, right| left.path.cmp(&right.path));

    entries
  }

  /// Sets the setting at dotted `path`, in snake or camel case, to `value` and returns it as it now reads, clamped.
  ///
  /// # Errors
  ///
  /// Returns the reason, leaving the settings unchanged, when the path names no setting or the value is refused.
  pub fn set_entry(&mut self, path: &str, value: &str) -> Result<GameSettingEntry, String> {
    if let Some(binding) = GameBindingPath::parse(path) {
      return Ok(self.set_binding(&binding, value));
    }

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

  /// Formats `value` of the setting at `path` as `set_entry` reads it; `None` for a path that names no setting.
  pub fn format_entry(path: &str, value: Option<&SettingValue>) -> Option<String> {
    Self::find_field(path).map(|field| SettingWords::format(&field.kind, value))
  }

  /// Returns the description of the setting or the key binding at `path`; `None` for a group or an unknown path.
  pub(crate) fn find_field(path: &str) -> Option<SettingField> {
    if let Some(binding) = GameBindingPath::parse(path) {
      return Some(binding.describe());
    }

    let keys: Vec<String> = Self::list_keys(path);

    Self::describe().find_field(keys.iter().map(String::as_str)).cloned()
  }

  /// Returns the text of the player's key at `path`, `none` where the tree's binding applies.
  pub fn get_binding(&self, path: &GameBindingPath) -> GameSettingEntry {
    let bindings: &GameBindingSettings = if path.is_secondary {
      &self.input.bindings_secondary
    } else {
      &self.input.bindings
    };

    GameSettingEntry {
      path: path.format(),
      value: String::from(bindings.get(&path.action).unwrap_or(SettingWords::UNSET)),
    }
  }

  /// Sets the player's key at `path` to `value`, a key or `none`, and returns it as it now reads.
  fn set_binding(&mut self, path: &GameBindingPath, value: &str) -> GameSettingEntry {
    let value: &str = value.trim();
    let key: Option<String> = (!value.eq_ignore_ascii_case(SettingWords::UNSET)).then(|| String::from(value));

    if path.is_secondary {
      self.input.bindings_secondary.set(&path.action, key);
    } else {
      self.input.bindings.set(&path.action, key);
    }

    self.get_binding(path)
  }

  /// Lists the player's main and second keys.
  fn list_bindings(&self) -> impl Iterator<Item = GameSettingEntry> {
    [(false, &self.input.bindings), (true, &self.input.bindings_secondary)]
      .into_iter()
      .flat_map(|(is_secondary, bindings)| {
        bindings.iter().map(move |(action, key)| GameSettingEntry {
          path: GameBindingPath {
            action: String::from(action),
            is_secondary,
          }
          .format(),
          value: String::from(key),
        })
      })
  }

  /// Splits dotted `path`, in snake or camel case, into the schema's keys, such as `frameRate` for `frame_rate`.
  pub(crate) fn list_keys(path: &str) -> Vec<String> {
    path
      .split(Self::SEPARATOR)
      .map(SettingWords::format_camel_case)
      .collect()
  }

  /// Joins the schema's `keys` into the dotted snake-case path the console and the file use.
  pub fn format_path(keys: &[&str]) -> String {
    SettingWords::format_path(keys, Self::SEPARATOR)
  }
}
