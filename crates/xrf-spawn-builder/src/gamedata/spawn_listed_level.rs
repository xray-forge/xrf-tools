use serde::Serialize;

/// A level of the game's level list.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnListedLevel {
  /// Directory name, as used in a request.
  pub name: String,
  /// Name used for the level in a graph point's connection.
  pub caption: String,
  pub id: u8,
  /// Whether the level's directory holds `level.ai`, `level.spawn` and `level.game`.
  pub is_complete: bool,
}
