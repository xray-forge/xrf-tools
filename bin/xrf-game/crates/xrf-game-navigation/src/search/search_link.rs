/// A step a search may take from one node to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SearchLink {
  pub(crate) to: u32,
  /// Where the search keeps what it knows of the node, from zero and close together.
  pub(crate) slot: usize,
  /// What the step costs.
  pub(crate) cost: u32,
  /// What going on from the node to the goal costs at least.
  pub(crate) estimate: u32,
}
