use crate::panel::graph::devtools_graph_edge::DevtoolsGraphEdge;
use crate::panel::graph::devtools_graph_node::DevtoolsGraphNode;

/// Directed graph drawn in a panel, such as a state machine.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DevtoolsGraph {
  /// Nodes; the graph is laid out down from the first.
  pub nodes: Vec<DevtoolsGraphNode>,
  pub edges: Vec<DevtoolsGraphEdge>,
}
