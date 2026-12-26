use crate::search::search_link::SearchLink;

/// Nodes, steps and goal searched by [`AStar`](crate::search::a_star::AStar).
pub(crate) trait SearchSpace {
  /// Returns the step a search starts with, which costs nothing, or `None` for a node outside the space.
  fn enter(&mut self, node: u32) -> Option<SearchLink>;

  /// Returns whether a search ends at `node`.
  fn is_goal(&self, node: u32) -> bool;

  /// Adds every step that leads on from `node` to `links`.
  fn collect_links(&mut self, node: u32, links: &mut Vec<SearchLink>);
}
