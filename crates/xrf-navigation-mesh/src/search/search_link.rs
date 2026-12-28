/// Step to a node `N` in a [`SearchSpace`](crate::search::search_space::SearchSpace).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SearchLink<N> {
  pub(crate) to: N,
  /// Place of the node in the search's buffers, below the size of the space.
  pub(crate) slot: usize,
  /// Cost of the step.
  pub(crate) cost: u32,
  /// Least cost left from the node to a goal.
  pub(crate) estimate: u32,
}
