use serde::Serialize;

use crate::setting_kind::SettingKind;

/// One of the settings as an editor of them offers it: the kind of value it takes, what none means where it may be
/// unset, and whether it is a tunable rather than the player's.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingField {
  #[serde(flatten)]
  pub kind: SettingKind,
  /// What none, the setting unset, means (`no limit`, `the first that starts`); none where it is always set.
  pub none: Option<String>,
  /// Whether it is a tunable that the level's look, the weather or development chooses: drawn and set like any other,
  /// but left out of a player's menu.
  pub is_tuning: bool,
}

/// A field of `kind` that is always set and is the player's.
impl From<SettingKind> for SettingField {
  fn from(kind: SettingKind) -> Self {
    Self {
      kind,
      none: None,
      is_tuning: false,
    }
  }
}
