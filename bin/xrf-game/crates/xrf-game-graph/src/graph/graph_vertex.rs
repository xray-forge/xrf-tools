use xrf_math::glam::Vec3;

/// Vertex of the world graph (`CGameGraph::CVertex`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphVertex {
  /// Id of its level.
  pub level: u8,
  /// Node of the level's navigation grid under it.
  pub level_vertex: u32,
  /// Position in level space, where objects placed at the vertex stand.
  pub level_point: Vec3,
  /// Position in the combined game space, for distances across levels.
  pub game_point: Vec3,
  /// Terrain kind, matched against the terrain masks of monsters (`vertex_type`).
  pub kind: [u8; 4],
}
