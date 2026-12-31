use crate::search::search_link::SearchLink;

/// Nodes, steps and goal searched by [`AStar`](crate::search::a_star::AStar).
pub(crate) trait SearchSpace {
  /// Record that a search keeps of a node it reached. The cheapest way to a node decides it.
  type Node: Copy + Default;

  /// Returns the step a search starts with, which costs nothing.
  fn enter(&mut self) -> SearchLink<Self::Node>;

  /// Returns whether a search ends at `node`.
  fn is_goal(&self, node: Self::Node) -> bool;

  /// Adds every step that leads on from `node` to `links`.
  fn collect_links(&mut self, node: Self::Node, links: &mut Vec<SearchLink<Self::Node>>);
}
