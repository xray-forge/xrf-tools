use xrf_math::glam::Vec3;

/// Vertex of the game graph (`CGameGraph::CVertex`).
#[derive(Clone, Debug, PartialEq)]
pub struct GameVertex {
  /// Id of its graph level.
  pub level: u8,
  /// Node of the level graph under it.
  pub level_vertex: u32,
  /// Position in level space, where objects placed at the vertex stand.
  pub level_point: Vec3,
  /// Position in the combined game space, for distances across levels.
  pub game_point: Vec3,
  /// Terrain kind, matched against the terrain masks of monsters (`vertex_type`).
  pub kind: [u8; 4],
  /// Index of the first of its `edge_count` edges in the graph's edges.
  pub first_edge: u32,
  pub edge_count: u8,
}
