use xrf_math::glam::Vec3;

/// Game graph vertex (`CGameGraph::CVertex`): level and game-space positions, level node, terrain kind and edge range.
#[derive(Clone, Debug, PartialEq)]
pub struct GameVertex {
  /// Graph level id.
  pub level: u8,
  /// Level graph node under it.
  pub level_vertex: u32,
  /// Position in level space, where objects placed at it stand.
  pub level_point: Vec3,
  /// Position in combined game space, used for cross-level distances.
  pub game_point: Vec3,
  /// Terrain kind bytes matched against monster terrain masks (`vertex_type`).
  pub kind: [u8; 4],
  /// First of its `edge_count` edges in the graph's edge list.
  pub first_edge: u32,
  pub edge_count: u8,
}
