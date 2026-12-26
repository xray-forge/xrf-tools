use serde::Serialize;

/// Objects of a level's spawn list written verbatim for one reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSpawnVerbatimGroup {
  /// Reason the typed read refused them, as in each record.
  pub reason: String,
  pub objects: usize,
}
