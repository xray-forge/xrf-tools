use xrf_math::glam::Vec3;

/// Point on the ground of the level's AI map, and its node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavFloorLocation {
  /// Engine-space position on the ground.
  pub position: Vec3,
  /// Node of the map under the position, X-Ray's `level_vertex_id`.
  pub level_vertex: u32,
}
