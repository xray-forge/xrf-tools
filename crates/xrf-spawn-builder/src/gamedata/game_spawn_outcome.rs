use serde::Serialize;
use uuid::Uuid;
use xrf_report::Report;

/// Result of a game spawn build from a gamedata root.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSpawnOutcome {
  /// Path of the written spawn file.
  pub path: String,
  /// Names of the levels built, in id order.
  pub levels: Vec<String>,
  pub guid: Uuid,
  pub graph_guid: Uuid,
  pub objects: u32,
  pub artefact_points: u32,
  pub patrols: u32,
  pub report: Report,
}
