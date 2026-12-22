use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

/// A point on the ground of a level's navigation grid and the node it stands on (Unreal `FNavLocation`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct NavigationLocation {
  /// Engine-space position, its height on the node's plane.
  pub position: Vec3,
  /// Node of the grid under the position. xray16: `level_vertex_id`.
  #[archived(required)]
  pub level_vertex: u32,
}
