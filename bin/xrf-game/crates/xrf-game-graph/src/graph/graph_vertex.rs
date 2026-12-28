use xrf_math::glam::Vec3;

use crate::graph::level_id::LevelId;

/// Vertex of the world graph (`CGameGraph::CVertex`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphVertex {
  pub level: LevelId,
  /// Position in level space, where objects placed at the vertex stand.
  pub level_point: Vec3,
  /// Position in the combined game space, for distances across levels.
  pub game_point: Vec3,
  /// Terrain kind, matched against the terrain masks of monsters (`vertex_type`).
  pub kind: [u8; 4],
}
