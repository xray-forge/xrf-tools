use serde::Serialize;

use crate::setting_kind::SettingKind;

/// Description of one setting.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingField {
  #[serde(flatten)]
  pub kind: SettingKind,
  /// Meaning of an unset value, such as `no limit`; `None` when the setting is always set.
  pub none: Option<String>,
  /// Whether it is a tunable, chosen by the level's look, the weather or development and left out of a player's menu.
  pub is_tuning: bool,
}

/// Creates a field that is always set and is not a tunable.
impl From<SettingKind> for SettingField {
  fn from(kind: SettingKind) -> Self {
    Self {
      kind,
      none: None,
      is_tuning: false,
    }
  }
}
