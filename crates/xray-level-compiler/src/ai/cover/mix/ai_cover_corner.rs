use crate::ai::cover::ai_node_covers::AiNodeCovers;

/// Corner node with its traced covers.
#[derive(Clone, Copy, Debug)]
pub struct AiCoverCorner {
  /// Index among the map's nodes.
  pub node: u32,
  pub covers: AiNodeCovers,
}
