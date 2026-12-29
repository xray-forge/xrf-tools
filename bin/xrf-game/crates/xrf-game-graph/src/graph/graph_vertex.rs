use xrf_math::glam::Vec3;

use crate::graph::graph_vertex_id::GraphVertexId;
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

impl GraphVertex {
  /// Returns the one of `vertices` whose level point is nearest to `position` in level space, the first of equals.
  pub(super) fn find_nearest<'a>(
    vertices: impl Iterator<Item = (GraphVertexId, &'a Self)>,
    position: Vec3,
  ) -> Option<GraphVertexId> {
    vertices
      .min_by(|(_, one), (_, other)| {
        one
          .level_point
          .distance_squared(position)
          .total_cmp(&other.level_point.distance_squared(position))
      })
      .map(|(id, _)| id)
  }
}
