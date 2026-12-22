use crate::search::search_link::SearchLink;

/// What [`AStar`](crate::search::a_star::AStar) searches: the nodes, the steps between them and the goal.
pub(crate) trait SearchSpace {
  /// Returns the step a search starts by, which costs nothing; `None` for a node outside the space.
  fn enter(&mut self, node: u32) -> Option<SearchLink>;

  /// Returns whether a search ends at `node`.
  fn is_goal(&self, node: u32) -> bool;

  /// Adds every step that leads on from `node` to `links`.
  fn collect_links(&mut self, node: u32, links: &mut Vec<SearchLink>);
}
