use serde::Serialize;

/// Counts of a level's AI map and its links.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelAiGraphStats {
  pub nodes: u32,
  /// Links to a node of the map, each direction counted separately.
  pub links: u64,
  /// Links from a node to itself, which the engine's path search cannot take.
  pub self_links: u64,
  /// Links whose target does not link back across the opposite edge.
  pub one_way_links: u64,
  /// Nodes a one-way link reaches, xrAI `-verify`'s "single linked nodes".
  pub one_way_nodes: u32,
  /// Disconnected parts of the map, a link joining nodes in either direction.
  pub components: u32,
  pub largest_component: u32,
}
