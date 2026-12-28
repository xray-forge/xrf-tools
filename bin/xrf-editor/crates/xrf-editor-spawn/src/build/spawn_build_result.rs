use serde::Serialize;
use xray_spawn_builder::GameSpawnOutcome;
use xrf_job::JobOutcome;

/// Outcome of a game spawn build, with the written spawn when it completed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpawnBuildResult {
  pub(crate) outcome: JobOutcome,
  pub(crate) spawn: Option<GameSpawnOutcome>,
}
