use xrf_setting_schema::{SettingField, SettingKind, SettingNumber, SettingWords};

use crate::game_settings::GameSettings;

/// Description `help <setting>` prints: the kind of value with its words, list or bounds, and the meaning of `none`.
///
/// It is read from the settings' schema (`GameSettings::describe_setting`).
pub struct GameSettingHelp;

impl GameSettingHelp {
  /// Returns `help`'s lines for the setting at dotted snake-case `path`; `None` when it names a group or nothing.
  pub fn list_lines(path: &str) -> Option<Vec<String>> {
    let SettingField { kind, none, .. } = GameSettings::describe_setting(path)?;
    let kind: String = Self::describe_kind(kind);

    Some(match none {
      Some(none) => vec![kind, format!("or {}: {none}", SettingWords::UNSET)],
      None => vec![kind],
    })
  }

  /// Describes the values a kind takes: a choice's words, a supplied list's name, or a number's bounds.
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
        SettingWords::format_fraction(min),
        SettingWords::format_fraction(max)
      ),
      SettingKind::Choice { values } => format!("one of {}", values.join(", ")),
      SettingKind::Supplied { list } => format!("one of the {list} the game lists"),
      SettingKind::List { .. } => String::from("a list, its values separated by commas, replaced whole"),
    }
  }
}
