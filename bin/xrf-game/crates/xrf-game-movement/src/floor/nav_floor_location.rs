use xrf_math::glam::Vec3;

/// A point a creature stands on the level's AI map at, and the node under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavFloorLocation {
  /// Engine-space position on the ground.
  pub position: Vec3,
  /// Node of the map under the position. xray16: `level_vertex_id`.
  pub level_vertex: u32,
}
