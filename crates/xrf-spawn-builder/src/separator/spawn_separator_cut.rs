use xrf_math::Vector3d;

/// AI map nodes a space restrictor cuts off from the rest of their part of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnSeparatorCut {
  pub level: String,
  pub restrictor: String,
  /// Number of nodes outside the restrictor that are cut off by its border.
  pub nodes: u32,
  /// Lowest cut node.
  pub first_node: u32,
  pub first_position: Vector3d,
}

impl SpawnSeparatorCut {
  /// Describes the cut for a finding or an error, without the level's name.
  pub fn describe(&self) -> String {
    let Vector3d { x, y, z } = self.first_position;
    let restrictor: &str = &self.restrictor;
    let node: u32 = self.first_node;

    match self.nodes {
      1 => format!("Restrictor {restrictor} cuts off AI map node {node} at ({x:.1}, {y:.1}, {z:.1})"),
      nodes => format!(
        "Restrictor {restrictor} cuts off {nodes} AI map nodes, the first node {node} at ({x:.1}, {y:.1}, {z:.1})"
      ),
    }
  }
}
