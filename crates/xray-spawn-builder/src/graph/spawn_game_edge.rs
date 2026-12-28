use xray_spawn::GameVertexId;

/// An edge of a level's game graph: the target vertex, numbered within the level, and the length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnGameEdge {
  pub target: GameVertexId,
  pub distance: f32,
}
