/// Connected parts of an AI map (union-find), where a link joins two nodes in either direction. A part is named by its
/// lowest node.
#[derive(Clone, Debug)]
pub struct LevelAiParts {
  /// Parent of each node towards its part's root; a root is its own parent.
  parents: Vec<u32>,
}

impl LevelAiParts {
  /// Creates `count` nodes, each a part of its own.
  pub fn new(count: u32) -> Self {
    Self {
      parents: (0..count).collect(),
    }
  }

  /// Joins the parts of `first` and `second`, keeping the lower root.
  pub fn join(&mut self, first: u32, second: u32) {
    let (first, second) = (self.find(first), self.find(second));

    self.parents[first.max(second) as usize] = first.min(second);
  }

  /// Returns each node's part, named by its lowest node.
  pub fn into_names(mut self) -> Vec<u32> {
    (0..self.parents.len() as u32).map(|node| self.find(node)).collect()
  }

  /// Returns the root of `node`'s part, halving the path it walks.
  fn find(&mut self, mut node: u32) -> u32 {
    while self.parents[node as usize] != node {
      self.parents[node as usize] = self.parents[self.parents[node as usize] as usize];
      node = self.parents[node as usize];
    }

    node
  }
}
