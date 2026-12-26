use serde::{Deserialize, Serialize};

/// Options of a game spawn build.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSpawnOptions {
  /// Level the actor starts on, xrAI's `-start`; `None` keeps the actor's own level.
  pub start: Option<String>,
  /// Whether a restrictor that cuts an AI map apart is an error rather than a warning, as in xrAI without
  /// `-no_separator_check`.
  pub is_separator_strict: bool,
}
