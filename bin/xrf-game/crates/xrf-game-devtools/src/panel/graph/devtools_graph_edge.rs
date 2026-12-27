/// Directed edge of a `DevtoolsGraph`, between the indices of its nodes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DevtoolsGraphEdge {
  pub from: usize,
  pub to: usize,
  /// Short text drawn on it, such as the number of its row in a table beside the graph.
  pub label: String,
  /// Whether it can be followed now, drawn bright.
  pub is_open: bool,
}
