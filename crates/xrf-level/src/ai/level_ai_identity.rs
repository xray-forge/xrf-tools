use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_hash::ContentGuid;
use xrf_math::Vector3d;

use crate::ai::level_ai_header::LevelAiHeader;
use crate::ai::level_ai_node::LevelAiNode;

/// GUID of a `level.ai` and the graph it belongs to.
///
/// A game spawn names the map by its GUID and indexes its nodes, so only a map of the same graph may carry the same
/// GUID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelAiIdentity {
  /// GUID of the map's header, which the engine checks against the game spawn's.
  pub guid: Uuid,
  /// Graph name from [`Self::derive_graph`].
  pub graph: Uuid,
}

impl LevelAiIdentity {
  /// Creates the identity of the map with `header` and its `nodes` in order.
  pub fn of(header: &LevelAiHeader, nodes: impl Iterator<Item = LevelAiNode>) -> Self {
    Self {
      guid: header.guid,
      graph: Self::derive_graph(header, nodes),
    }
  }

  /// Returns the name of the graph a game spawn indexes, derived from the node count, the cell size, and each node's
  /// cell and links in order. Heights, planes, covers and light do not change it.
  pub fn derive_graph(header: &LevelAiHeader, nodes: impl Iterator<Item = LevelAiNode>) -> Uuid {
    let mut graph: ContentGuid = ContentGuid::new();

    graph.update(&header.count.to_le_bytes());
    graph.update(&header.size.to_le_bytes());

    for node in nodes {
      let position: Vector3d = header.get_node_position(&node);

      graph.update(&((position.x / header.size).round() as i32).to_le_bytes());
      graph.update(&((position.z / header.size).round() as i32).to_le_bytes());

      for link in node.links {
        graph.update(&(if link < header.count { link } else { u32::MAX }).to_le_bytes());
      }
    }

    Uuid::from_bytes(graph.finish())
  }
}
