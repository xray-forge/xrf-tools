use xrf_setting_schema::{SettingField, SettingKind, SettingSchema};

use crate::game_setting_words::GameSettingWords;
use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns what the setting at dotted snake-case `path` takes as the settings' schema describes it, its choices
  /// spelled as the console and the file write them (`GameSettingWords::format_choice`); `None` for a path that names
  /// a group or nothing.
  pub fn describe_setting(path: &str) -> Option<SettingField> {
    let keys: Vec<String> = path.split('.').map(Self::format_camel_case).collect();
    let field: SettingField = Self::describe().find_field(keys.iter().map(String::as_str))?.clone();
    let kind: SettingKind = match field.kind {
      SettingKind::Choice { values } => SettingKind::Choice {
        values: values
          .iter()
          .map(|value| GameSettingWords::format_choice(value))
          .collect(),
      },
      other => other,
    };

    Some(SettingField { kind, ..field })
  }
}
