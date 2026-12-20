use xrf_math::Vector3d;

/// AI map nodes a space restrictor cuts off from the rest of their part of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnSeparatorCut {
  pub level: String,
  pub restrictor: String,
  /// How many nodes, outside the restrictor, no path reaches without crossing its border.
  pub nodes: u32,
  /// The first of them, in node order.
  pub first_node: u32,
  pub first_position: Vector3d,
}

impl SpawnSeparatorCut {
  /// The message of a finding or a refusal for this cut. It leaves the level out, which each caller names.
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
