/// End of a leg.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LegGoal {
  /// Given node.
  Node(u32),
  /// First node reached of a region.
  Region(u32),
}
