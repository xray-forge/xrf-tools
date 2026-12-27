use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Point on the ground of a level's navigation grid, and its node (Unreal `FNavLocation`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct NavigationLocation {
  /// Engine-space position, its height on the node's plane.
  pub position: Vec3,
  /// Node of the grid under the position, X-Ray's `level_vertex_id`.
  #[state(required)]
  pub level_vertex: u32,
}
