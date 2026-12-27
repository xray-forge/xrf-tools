use serde::Serialize;

use crate::setting_kind::SettingKind;

/// Description of one setting.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingField {
  #[serde(flatten)]
  pub kind: SettingKind,
  /// Explanation of the setting, its field's doc comment; empty where a type is described without a field. It is left
  /// out of the serialized description.
  #[serde(skip)]
  pub about: String,
  /// Meaning of an unset value, such as `no limit`; `None` when the setting is always set.
  pub none: Option<String>,
  /// Whether it is a tunable, chosen by the level's look, the weather or development and left out of a player's menu.
  pub is_tuning: bool,
}

/// Creates a field that is always set, is not a tunable and has no explanation.
impl From<SettingKind> for SettingField {
  fn from(kind: SettingKind) -> Self {
    Self {
      kind,
      about: String::new(),
      none: None,
      is_tuning: false,
    }
  }
}
