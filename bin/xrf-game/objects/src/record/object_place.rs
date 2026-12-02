use xrf_math::glam::Vec3;

/// Object position written by the registry (`ObjectRegistry::move_to`, `teleport_to`): engine-space position, graph
/// level, and game and level vertices. The registry indexes objects by level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectPlace {
  pub position: Vec3,
  /// Graph level id; `None` off the graph.
  pub level: Option<u8>,
  pub game_vertex: Option<u16>,
  pub level_vertex: Option<u32>,
}
