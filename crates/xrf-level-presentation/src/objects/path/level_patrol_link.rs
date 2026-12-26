use serde::Serialize;

/// Patrol link between two point indices, weighted against the other links of its start point.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPatrolLink {
  pub from: u32,
  pub to: u32,
  pub weight: f32,
}
