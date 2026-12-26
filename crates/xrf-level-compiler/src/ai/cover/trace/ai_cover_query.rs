use crate::ai::ai_vertex::AiVertex;
use crate::ai::cover::ai_cover_node::AiCoverNode;

/// Finds the nodes a cover node traces its rays to (`Query::Perform`, `xrAI/compiler_cover.cpp`).
///
/// These are the nodes reached through links within `cover_distance`, listed in the engine's recursion order with the
/// cover node first. A node past the distance is marked and not walked through, as in the engine.
pub(crate) struct AiCoverQuery {
  /// Number of the query that last marked each node, so a new query clears nothing.
  marks: Vec<u32>,
  query: u32,
  stack: Vec<u32>,
  /// Nodes the last query found.
  pub list: Vec<u32>,
}

impl AiCoverQuery {
  /// `cover_sqr_dist`, 30 m squared.
  pub(crate) const SQUARED_REACH: f32 = 30.0 * 30.0;

  pub(crate) fn new(node_count: usize) -> Self {
    Self {
      marks: vec![0; node_count],
      query: 0,
      stack: Vec::new(),
      list: Vec::new(),
    }
  }

  /// Lists the nodes `start` reaches into [`Self::list`], in the engine's depth-first order.
  pub(crate) fn perform(&mut self, nodes: &[AiCoverNode], start: u32) {
    let base = nodes[start as usize].position;

    self.query += 1;
    self.list.clear();
    self.stack.clear();
    self.stack.push(start);

    while let Some(node) = self.stack.pop() {
      let Some(mark) = self.marks.get_mut(node as usize) else {
        continue;
      };

      if *mark == self.query {
        continue;
      }

      *mark = self.query;

      let at: &AiCoverNode = &nodes[node as usize];

      if base.distance_squared(&at.position) > Self::SQUARED_REACH {
        continue;
      }

      self.list.push(node);
      self
        .stack
        .extend(at.links.iter().rev().filter(|link| **link != AiVertex::NO_LINK));
    }
  }
}
