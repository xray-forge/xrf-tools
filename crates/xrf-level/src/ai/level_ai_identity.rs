use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xrf_chunk::ContentGuid;
use xrf_math::Vector3d;

use crate::ai::level_ai_header::LevelAiHeader;
use crate::ai::level_ai_node::LevelAiNode;

/// The identity a `level.ai` carries, with the graph it was given to.
///
/// A game spawn's game graph and cross table name the map by its GUID and index its nodes, so a map of the same graph
/// may carry the same GUID and still be loaded by the spawn, and one of another graph may not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelAiIdentity {
  /// The GUID of the map's header, which the engine holds the game spawn's to.
  pub guid: Uuid,
  /// The graph, as [`Self::derive_graph`] names it.
  pub graph: Uuid,
}

impl LevelAiIdentity {
  /// The identity of the map of `header`, whose nodes are `nodes` in their order.
  pub fn of(header: &LevelAiHeader, nodes: impl Iterator<Item = LevelAiNode>) -> Self {
    Self {
      guid: header.guid,
      graph: Self::derive_graph(header, nodes),
    }
  }

  /// The name of the graph a game spawn built against the map indexes: how many nodes, of what cell size, and each
  /// one's cell and links in order. Heights, planes, covers and light are no part of it, as no spawn names them.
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
