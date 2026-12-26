/// Step of a search from one node to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SearchLink {
  pub(crate) to: u32,
  /// Index of the search's data on the node, counted closely from zero.
  pub(crate) slot: usize,
  /// Cost of the step.
  pub(crate) cost: u32,
  /// Least cost of going on from the node to the goal.
  pub(crate) estimate: u32,
}
