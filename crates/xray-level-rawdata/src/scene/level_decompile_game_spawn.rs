use serde::Serialize;

/// Summary of the game spawn a decompile read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileGameSpawn {
  /// Path as given, such as `../../spawns/all.spawn`.
  pub file: String,
  /// Number of its objects taken into the scene; zero where the spawn does not hold the level.
  pub objects: usize,
  pub disagreements: usize,
  pub update_packets: usize,
}
