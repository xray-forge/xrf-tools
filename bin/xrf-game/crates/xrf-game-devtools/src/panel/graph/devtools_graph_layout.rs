use xrf_collections::VecDeque;

use crate::panel::graph::devtools_graph::DevtoolsGraph;

/// Places of a graph's nodes: rows down from the first node, each node in the row of its shortest path from there.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct DevtoolsGraphLayout {
  /// Nodes of each row by index, in the order they are drawn from the left.
  pub(crate) rows: Vec<Vec<usize>>,
}

impl DevtoolsGraphLayout {
  /// Lays out `graph`. A node that nothing leads to starts at the top row, and what only it leads to follows below.
  pub(crate) fn of(graph: &DevtoolsGraph) -> Self {
    let mut depths: Vec<Option<usize>> = vec![None; graph.nodes.len()];
    let mut rows: Vec<Vec<usize>> = Vec::new();

    for root in 0..graph.nodes.len() {
      if depths[root].is_some() {
        continue;
      }

      let mut open: VecDeque<(usize, usize)> = VecDeque::from([(root, 0)]);

      while let Some((node, depth)) = open.pop_front() {
        // An edge may name a node that is not there, which is then not drawn.
        let Some(place @ None) = depths.get_mut(node) else {
          continue;
        };

        *place = Some(depth);

        if rows.len() <= depth {
          rows.resize_with(depth + 1, Vec::new);
        }

        rows[depth].push(node);
        open.extend(
          graph
            .edges
            .iter()
            .filter(|edge| edge.from == node)
            .map(|edge| (edge.to, depth + 1)),
        );
      }
    }

    Self { rows }
  }
}
