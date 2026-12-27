use xrf_setting_schema::{SettingChoice, SettingField, SettingKind, SettingSchema, SettingWords};

use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns the schema's description of the setting at dotted snake-case `path`; `None` for a group or an unknown
  /// path.
  ///
  /// Choices are spelled as the console and the file write them.
  pub fn describe_setting(path: &str) -> Option<SettingField> {
    let keys: Vec<String> = Self::list_keys(path);
    let field: SettingField = Self::describe().find_field(keys.iter().map(String::as_str))?.clone();
    let kind: SettingKind = match field.kind {
      SettingKind::Choice { values } => SettingKind::Choice {
        values: values
          .into_iter()
          .map(|SettingChoice { value, about }| SettingChoice {
            value: SettingWords::format_choice(&value),
            about,
          })
          .collect(),
      },
      other => other,
    };

    Some(SettingField { kind, ..field })
  }
}
