use xrf_setting_schema::{SettingChoice, SettingField, SettingKind, SettingWords};

use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns the description of the setting or the key binding at dotted snake-case `path`; `None` for a group or an
  /// unknown path.
  ///
  /// Choices are spelled as the console and the file write them.
  pub fn describe_setting(path: &str) -> Option<SettingField> {
    let field: SettingField = Self::find_field(path)?;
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
