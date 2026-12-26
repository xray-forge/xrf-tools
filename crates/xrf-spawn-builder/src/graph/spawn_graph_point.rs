use xrf_math::Vector3d;

/// A graph point of a level, which becomes a game vertex (`CGameGraphBuilder::load_graph_point`).
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnGraphPoint {
  pub name: String,
  pub position: Vector3d<f32>,
  pub node: u32,
  pub locations: [u8; 4],
  /// Graph point on another level this one connects to; empty for none.
  pub connection_point_name: String,
  pub connection_level_name: String,
}
