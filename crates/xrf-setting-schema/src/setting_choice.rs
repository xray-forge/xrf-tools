use serde::Serialize;

/// Value a choice setting takes, with its explanation.
///
/// It serializes as the value alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct SettingChoice {
  /// Value as it serializes.
  pub value: String,
  /// Explanation of the value, its variant's doc comment.
  #[serde(skip)]
  pub about: String,
}
