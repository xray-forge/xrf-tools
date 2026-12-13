use serde_json::Value;
use xrf_setting_schema::{SettingField, SettingKind, SettingNumber};

use crate::game_settings::GameSettings;
use crate::game_settings_group::GameSettingsGroup;

/// What `help <setting>` tells beyond a setting's value, read from its group's schema
/// (`GameSettingsGroup::describe_setting`): the kind it takes with its words, list or bounds, and what none means where
/// it may be unset.
pub struct GameSettingHelp;

impl GameSettingHelp {
  /// Returns `help`'s lines for the setting at dotted snake-case `path`; `None` when it names a group or nothing.
  pub fn list_lines(path: &str) -> Option<Vec<String>> {
    let SettingField { kind, none, .. } = GameSettingsGroup::describe_setting(path)?;
    let kind: String = Self::describe_kind(kind);

    Some(match none {
      Some(none) => vec![kind, format!("or {}: {none}", GameSettings::UNSET)],
      None => vec![kind],
    })
  }

  /// Tells what a kind of value takes: a choice's words, a supplied choice's list, a number's bounds as the console
  /// writes them.
  fn describe_kind(kind: SettingKind) -> String {
    match kind {
      SettingKind::Flag => String::from("a flag: true or false (on, off, yes, no, 1 and 0 too)"),
      SettingKind::Number(SettingNumber {
        min,
        max,
        is_integer: true,
        ..
      }) => format!("a whole number, held from {min} to {max}"),
      SettingKind::Number(SettingNumber { min, max, .. }) => format!(
        "a number, held from {} to {}",
        Self::format_fraction(min),
        Self::format_fraction(max)
      ),
      SettingKind::Choice { values } => format!("one of {}", values.join(", ")),
      SettingKind::Supplied { list } => format!("one of the {list} the game lists"),
      SettingKind::List { .. } => String::from("a list, its values separated by commas, replaced whole"),
    }
  }

  /// Writes a fractional bound as the console writes a fraction (`0.0`, `0.00001`).
  fn format_fraction(bound: f32) -> String {
    GameSettings::format_value(&Value::from(f64::from(bound)))
  }
}
