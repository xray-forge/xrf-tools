use crate::ai::cover::ai_node_covers::AiNodeCovers;

/// A corner node whose covers are traced.
#[derive(Clone, Copy, Debug)]
pub struct AiCoverCorner {
  /// Its index among the map's nodes.
  pub node: u32,
  pub covers: AiNodeCovers,
}
