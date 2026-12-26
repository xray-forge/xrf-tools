use crate::navigation::navigation_cell::NavigationCell;

/// Connected piece of the nodes in one cluster: a walk inside it leads from any of its nodes to any other (HPA*'s
/// cluster piece, Recast's region).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NavigationRegion {
  /// Cell in the middle of the nodes, which need not hold one.
  pub(crate) centre: NavigationCell,
  /// Component of regions that all lead to each other. A component is numbered after every one it leads to.
  pub(crate) component: u32,
}
