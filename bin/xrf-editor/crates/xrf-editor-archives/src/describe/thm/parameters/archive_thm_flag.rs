use serde::Serialize;

/// One flag of the texture parameters.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmFlag {
  /// SDK name of the flag.
  pub label: String,
  pub is_set: bool,
}
