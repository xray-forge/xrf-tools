use crate::navigation::navigation_cell::NavigationCell;

/// A connected piece of the nodes in one square of cells: from any of its nodes a walk inside it leads to any other
/// (HPA*'s cluster piece, Recast's region).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NavigationRegion {
  /// The cell in the middle of its nodes, which need not hold one.
  pub(crate) centre: NavigationCell,
  /// Its component: the regions that all lead to each other. A component is numbered after every one it leads to.
  pub(crate) component: u32,
}
