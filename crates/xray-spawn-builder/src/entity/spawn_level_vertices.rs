use xray_spawn::GameVertexId;

/// First vertex of a level in the merged graph, and that vertex's node.
pub(crate) struct SpawnLevelVertices {
  pub(crate) first: GameVertexId,
  pub(crate) first_node: u32,
}
