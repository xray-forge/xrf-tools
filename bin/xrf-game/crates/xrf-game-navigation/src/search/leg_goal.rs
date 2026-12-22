/// Where a leg ends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LegGoal {
  /// At a node.
  Node(u32),
  /// At whichever node of a region is reached first.
  Region(u32),
}
