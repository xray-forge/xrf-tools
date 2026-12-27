use serde::Serialize;

/// Value a choice setting takes, with its explanation.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SettingChoice {
  /// Value as it serializes.
  pub value: String,
  /// Explanation of the value, its variant's doc comment.
  pub about: String,
}
