use xrf_math::Vector3d;

/// One game vertex of a level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnLevelGraphPoint {
  /// Vertex id, equal to its index in the graph's vertex list.
  pub game_vertex_id: u16,
  /// Position on the level, in the engine's space.
  pub level_point: Vector3d,
}
