use serde_json::{Map, Value};
use xrf_setting_schema::SettingSchema;

use crate::game_setting_entry::GameSettingEntry;
use crate::game_setting_override::GameSettingOverride;
use crate::game_setting_words::GameSettingWords;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// Lists every setting in path order as the console and file write it; empty groups and group lists list nothing.
  pub fn get_entries(&self) -> Vec<GameSettingEntry> {
    let mut entries: Vec<GameSettingEntry> = Vec::new();

    if let Ok(Value::Object(root)) = serde_json::to_value(self) {
      Self::collect_entries(&root, "", &mut entries);
    }

    entries.sort_by(|left, right| left.path.cmp(&right.path));

    entries
  }

  /// Returns the settings with the setting at dotted `path` (snake or camel case) set to `value`, parsed as the file
  /// parses it and clamped to renderer bounds.
  ///
  /// # Errors
  ///
  /// Returns why the path names no setting or the value is not accepted.
  pub fn with_setting(&self, path: &str, value: &str) -> Result<Self, String> {
    let tree: Value = serde_json::to_value(self).map_err(|error| format!("the settings cannot be read: {error}"))?;
    let next: Value = Self::apply(
      &tree,
      &GameSettingOverride {
        path: path.to_owned(),
        value: value.to_owned(),
        origin: String::from("console"),
      },
    )?;

    let mut settings: Self =
      serde_json::from_value(next).map_err(|error| format!("'{value}' is not a value it takes: {error}"))?;

    settings.hold_to_bounds();

    Ok(settings)
  }

  /// Adds every value under `group` to `entries`, with path prefix `prefix`.
  fn collect_entries(group: &Map<String, Value>, prefix: &str, entries: &mut Vec<GameSettingEntry>) {
    for (key, value) in group {
      let path: String = format!("{prefix}{}", Self::format_snake_case(key));

      match value {
        Value::Object(inner) => Self::collect_entries(inner, &format!("{path}."), entries),
        Value::Array(items) if items.iter().any(Value::is_object) => {}
        _ => entries.push(GameSettingEntry {
          path,
          value: Self::format_value(value),
        }),
      }
    }
  }

  /// Formats `value` as the settings file writes it (`GameSettingWords`): a variant in snake case, other text as is, a
  /// fraction JSON widened from an `f32` in its shortest text, a list comma-separated.
  fn format_value(value: &Value) -> String {
    match value {
      Value::String(text) => GameSettingWords::format_choice(text),
      Value::Array(items) => items.iter().map(Self::format_value).collect::<Vec<String>>().join(", "),
      Value::Null => String::from(Self::UNSET),
      Value::Number(number) if number.is_f64() => number.as_f64().map_or_else(String::new, Self::format_fraction),
      other => other.to_string(),
    }
  }

  /// Formats a fraction JSON widened from a stored `f32` (`0.7` to `0.699999988079071`) as that `f32`, a wider one as
  /// it is.
  fn format_fraction(value: f64) -> String {
    let narrow: f32 = value as f32;

    if f64::from(narrow) == value {
      GameSettingWords::format_fraction(narrow)
    } else {
      value.to_string()
    }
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
}
