use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::graph::level_graph_edge::LevelGraphEdge;

/// Vertex of a [`crate::LevelGraph`], named by its place in it.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct LevelGraphVertex {
  /// Position on the level.
  pub position: Vec3,
  /// Terrain kind, as [`crate::GraphVertex::kind`] has it.
  pub kind: [u8; 4],
  pub edges: Vec<LevelGraphEdge>,
}
