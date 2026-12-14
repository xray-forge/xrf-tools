use serde::Serialize;

/// Patrol link from a point: the target point index and its probability among the point's links.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPatrolLink {
  pub from: u32,
  pub to: u32,
  pub weight: f32,
}
